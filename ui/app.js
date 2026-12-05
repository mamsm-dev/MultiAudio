'use strict';
(async () => {
  const $ = (id) => document.getElementById(id);
  const read = (key, fallback) => {
    try { return JSON.parse(localStorage.getItem(key)) ?? fallback; } catch { return fallback; }
  };
  const save = (key, value) => localStorage.setItem(key, JSON.stringify(value));

  const state = {
    platform: await window.api.platform(),
    lang: read('lang', 'fa'),
    colorMode: read('colorMode', 'default'), // 'default' (design system) or 'system'
    accent: '#A9DDF5',
    theme: read('theme', matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'),
    selected: new Set(read('selected', [])),
    settings: read('settings', {}), // Windows volume and mute per device
    delays: read('delays', {}), // { id: { on, seconds } }
    tab: 'devices',
    apps: [],
    devices: [],
    active: false,
    busy: false,
    error: null,
    update: null,
  };
  const isWindows = state.platform === 'win32';
  const t = (key) => window.I18N[state.lang][key];

  const visible = () => state.devices.filter((d) => $('showAll').checked || d.bluetooth || d.isDefault);
  // The Windows default output always plays, so it counts as selected.
  const isOn = (d) => (isWindows && d.isDefault) || state.selected.has(d.id);
  const chosen = () => visible().filter(isOn);
  const canStart = () => chosen().length >= 2;

  // Persian puts the percent sign after the number in reading order.
  const percent = (value) => `${value}${t('percent')}`;
  const MAX_DELAY = 10;
  // Redrawing replaces the controls, so it waits while one is being dragged or typed in.
  let dragging = false;
  const editing = () => dragging || document.activeElement?.matches('.delay-input, select');
  const delayOf = (id) => ({ on: false, seconds: 0, ...state.delays[id] });
  const effectiveDelay = (id) => (delayOf(id).on ? delayOf(id).seconds : 0);
  const delaysFor = (devices) => Object.fromEntries(devices.map((d) => [d.id, effectiveDelay(d.id)]));

  function remember(device) {
    const { volume, muted } = device;
    state.settings[device.id] = { volume, muted };
    save('settings', state.settings);
  }

  function muteButton(device) {
    const button = document.createElement('button');
    button.className = 'mute';
    const label = t(device.muted ? 'unmute' : 'mute');
    button.title = label;
    button.setAttribute('aria-label', `${label} ${device.name}`);
    button.setAttribute('aria-pressed', String(device.muted));
    button.innerHTML = window.ICONS[device.muted ? 'muted' : 'sound'];
    button.addEventListener('click', async () => {
      const muted = !device.muted;
      try {
        await window.api.mute(device.id, muted);
        device.muted = muted;
        if (isWindows) remember(device);
        render();
      } catch (err) {
        showError(err);
      }
    });
    return button;
  }

  // --fill lets the light theme colour the part of the track before the thumb.
  const paint = (input) => input.style.setProperty('--fill', `${(input.value / input.max) * 100}%`);

  function range(value, max, step, label) {
    const input = document.createElement('input');
    Object.assign(input, { type: 'range', min: 0, max, step });
    input.value = value;
    input.setAttribute('aria-label', label);
    input.addEventListener('input', () => paint(input));
    paint(input);
    return input;
  }

  function row(...children) {
    const el = document.createElement('div');
    el.className = 'slider';
    el.append(...children);
    return el;
  }

  // Live volume: one request at a time, always finishing with the newest value.
  function latestOnly(apply) {
    const wanted = new Map();
    let sending = false;
    return async (id, value) => {
      wanted.set(id, value);
      if (sending) return;
      sending = true;
      while (wanted.size) {
        const [next, volume] = wanted.entries().next().value;
        wanted.delete(next);
        await apply(next, volume).catch(showError);
      }
      sending = false;
    };
  }
  const sendVolume = latestOnly((id, value) => window.api.volume(id, value));
  const sendAppVolume = latestOnly((id, value) => window.api.appVolume(id, value));

  function volumeRow(device) {
    const name = document.createElement('span');
    name.textContent = t('volume');
    const input = range(device.volume, 100, 1, `${t('volume')} ${device.name}`);
    const out = document.createElement('output');
    out.dir = 'auto';
    out.textContent = percent(device.volume);
    input.addEventListener('input', () => {
      device.volume = Number(input.value);
      out.textContent = percent(input.value);
      if (isWindows) remember(device);
      sendVolume(device.id, device.volume);
    });
    return row(name, input, out);
  }

  // Linux has to rebuild the audio route to change a delay.
  async function applyDelay(device) {
    if (isWindows) {
      await window.api.delay(device.id, effectiveDelay(device.id));
      return;
    }
    if (!state.active || !state.selected.has(device.id)) return;
    state.busy = true;
    state.error = null;
    render();
    let failure = null;
    try {
      const targets = chosen();
      await window.api.start(targets.map((d) => d.id), delaysFor(targets));
    } catch (err) {
      failure = err;
    }
    state.busy = false;
    await refresh(true);
    if (failure) showError(failure);
  }

  // Accepts Persian and Arabic digits and decimal separators as well as Latin ones.
  const parseSeconds = (text) => {
    const latin = text.trim()
      .replace(/[۰-۹٠-٩]/g, (c) => String(c.charCodeAt(0) & 0xf))
      .replace(/[٫,\/]/g, '.');
    const value = Number(latin);
    return Number.isFinite(value) ? Math.round(Math.max(0, Math.min(MAX_DELAY, value)) * 100) / 100 : null;
  };

  function delayRow(device) {
    const current = delayOf(device.id);
    const toggleLabel = document.createElement('label');
    const box = document.createElement('input');
    box.type = 'checkbox';
    box.checked = current.on;
    box.disabled = state.busy;
    toggleLabel.append(box, ` ${t('delay')}`);

    const input = document.createElement('input');
    Object.assign(input, { type: 'text', inputMode: 'decimal', className: 'delay-input', dir: 'ltr', value: String(current.seconds) });
    input.setAttribute('aria-label', `${t('delay')} (${t('seconds')}) ${device.name}`);
    input.disabled = !current.on || state.busy;

    const unit = document.createElement('span');
    const range = document.createElement('bdi');
    range.dir = 'ltr';
    range.textContent = `0–${MAX_DELAY}`;
    unit.append(`${t('seconds')} (`, range, ')');

    const store = (seconds) => {
      state.delays[device.id] = { on: box.checked, seconds };
      save('delays', state.delays);
    };
    box.addEventListener('change', () => {
      const { seconds } = delayOf(device.id);
      store(seconds);
      input.disabled = !box.checked;
      if (seconds > 0) applyDelay(device);
    });
    // Applied on Enter or when the field loses focus.
    input.addEventListener('change', () => {
      const previous = delayOf(device.id).seconds;
      const seconds = parseSeconds(input.value) ?? previous;
      input.value = String(seconds);
      if (seconds === previous) return;
      store(seconds);
      applyDelay(device);
    });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') input.blur();
    });
    return row(toggleLabel, input, unit);
  }

  function card(device) {
    const el = document.createElement('div');
    el.className = 'device' + (isOn(device) ? ' selected' : '') + (device.muted && !device.isDefault ? ' muted' : '');
    const head = document.createElement('label');
    head.className = 'head';
    const box = document.createElement('input');
    box.type = 'checkbox';
    box.checked = isOn(device);
    box.disabled = state.active || state.busy || (isWindows && device.isDefault);
    box.addEventListener('change', () => {
      state.selected[box.checked ? 'add' : 'delete'](device.id);
      save('selected', [...state.selected]);
      state.error = null;
      render();
    });
    const name = document.createElement('span');
    name.className = 'name';
    const text = document.createElement('bdi');
    text.textContent = device.name;
    name.append(text);
    head.append(box, name);
    for (const [show, text] of [[device.bluetooth, 'Bluetooth'], [device.isDefault, t('defaultOut')]]) {
      if (!show) continue;
      const badge = document.createElement('span');
      badge.className = 'badge';
      badge.textContent = text;
      head.append(badge);
    }
    // Outside the label, so pressing it does not toggle the checkbox.
    const top = document.createElement('div');
    top.className = 'top';
    top.append(head);
    if (!device.isDefault) top.append(muteButton(device));
    el.append(top);
    // The default output on Windows is controlled by Windows itself.
    if (!device.isDefault) {
      el.append(volumeRow(device), delayRow(device));
    }
    return el;
  }

  function outputPicker(app) {
    const select = document.createElement('select');
    select.setAttribute('aria-label', `${t('output')} ${app.name}`);
    const options = state.devices.map((d) => [d.id, d.name]);
    if (state.active) options.unshift(['multiaudio', t('allSelected')]);
    select.append(...options.map(([value, text]) => new Option(text, value)));
    select.value = app.output ?? '';
    select.addEventListener('change', async () => {
      const output = select.value;
      select.blur();
      try {
        await window.api.appOutput(app.id, output);
      } catch (err) {
        showError(err);
      }
      await refresh(true);
    });
    const name = document.createElement('span');
    name.textContent = t('output');
    return row(name, select);
  }

  function appCard(app) {
    const el = document.createElement('div');
    el.className = 'device' + (app.muted ? ' muted' : '');
    const top = document.createElement('div');
    top.className = 'top';
    const title = document.createElement('div');
    title.className = 'title';
    for (const [className, text] of [['name', app.name], ['detail', app.detail]]) {
      const line = document.createElement('bdi');
      line.className = className;
      line.textContent = text;
      title.append(line);
    }
    const mute = document.createElement('button');
    mute.className = 'mute';
    mute.title = t(app.muted ? 'unmute' : 'mute');
    mute.setAttribute('aria-label', `${mute.title} ${app.name}`);
    mute.setAttribute('aria-pressed', String(app.muted));
    mute.innerHTML = window.ICONS[app.muted ? 'muted' : 'sound'];
    mute.addEventListener('click', async () => {
      try {
        await window.api.appMute(app.id, !app.muted);
        await refresh(true);
      } catch (err) {
        showError(err);
      }
    });
    top.append(title, mute);

    const name = document.createElement('span');
    name.textContent = t('volume');
    const input = range(app.volume, 100, 1, `${t('volume')} ${app.name}`);
    const out = document.createElement('output');
    out.dir = 'auto';
    out.textContent = percent(app.volume);
    input.addEventListener('input', () => {
      app.volume = Number(input.value);
      out.textContent = percent(input.value);
      sendAppVolume(app.id, app.volume);
    });
    el.append(top, row(name, input, out));
    if (app.output !== null && app.output !== undefined) el.append(outputPicker(app));
    return el;
  }

  function renderApps() {
    const onApps = state.tab === 'apps';
    $('devices').hidden = onApps;
    $('deviceBar').hidden = onApps;
    $('apps').hidden = !onApps;
    $('mixer').hidden = !(onApps && isWindows);
    $('note').hidden = !isWindows;
    $('note').textContent = t(onApps ? 'mixerNote' : 'winNote');
    $('tabDevices').setAttribute('aria-pressed', String(!onApps));
    $('tabApps').setAttribute('aria-pressed', String(onApps));
    if (state.apps.length) {
      $('apps').replaceChildren(...state.apps.map(appCard));
    } else {
      const empty = document.createElement('p');
      empty.className = 'empty';
      empty.textContent = t('noApps');
      $('apps').replaceChildren(empty);
    }
  }

  function renderControls() {
    const toggle = $('toggle');
    toggle.textContent = state.active ? t('stop') : t('start');
    toggle.disabled = state.busy || (!state.active && !canStart());
    const status = $('status');
    status.className = state.error ? 'error' : state.active ? 'on' : '';
    status.textContent = state.error ?? (state.active ? t('playing') : canStart() ? t('ready') : t(isWindows ? 'NO_TARGET' : 'pick'));
  }

  function render() {
    document.documentElement.lang = state.lang;
    document.documentElement.dir = state.lang === 'fa' ? 'rtl' : 'ltr';
    document.documentElement.dataset.theme = state.theme;
    document.querySelectorAll('[data-t]').forEach((n) => { n.textContent = t(n.dataset.t); });
    $('lang').textContent = t('other');
    const dark = state.theme === 'dark';
    $('theme').innerHTML = window.ICONS[dark ? 'sun' : 'moon'];
    $('theme').title = t(dark ? 'light' : 'dark');
    $('theme').setAttribute('aria-label', $('theme').title);
    const system = state.colorMode === 'system';
    $('color').innerHTML = window.ICONS.palette;
    $('color').title = t('systemColor');
    $('color').setAttribute('aria-label', t('systemColor'));
    $('color').setAttribute('aria-pressed', String(system));
    paintColors();
    const list = visible();
    if (list.length) {
      $('devices').replaceChildren(...list.map(card));
    } else {
      const empty = document.createElement('p');
      empty.className = 'empty';
      empty.textContent = t('empty');
      $('devices').replaceChildren(empty);
    }
    renderApps();
    renderUpdate();
    renderControls();
  }

  function renderUpdate() {
    $('update').hidden = !state.update;
    if (state.update) $('updateText').textContent = t('update').replace('{v}', state.update);
  }

  function showError(error) {
    const err = typeof error === 'string' ? new Error(error) : error;
    const code = Object.keys(window.I18N.en).find((k) => /^[A-Z_]+$/.test(k) && err.message.includes(k));
    state.error = code ? t(code) : `${t('failed')}: ${err.message}`;
    renderControls();
  }

  let signature = '';
  async function refresh(force = false, rescanning = false) {
    if (state.busy || (!force && editing())) return;
    try {
      const { devices, active } = await window.api.list(rescanning);
      const apps = state.tab === 'apps' ? await window.api.apps() : state.apps;
      // A drag or typing may have started while the list was loading.
      if (!force && editing()) return;
      // Windows volume and mute belong to this app, so the saved values are applied here.
      if (isWindows) devices.forEach((d) => Object.assign(d, state.settings[d.id]));
      const next = JSON.stringify([active, devices.map((d) => [d.id, d.name, d.volume, d.muted, d.isDefault, d.bluetooth]), apps]);
      const dropped = isWindows && state.active && !active;
      state.devices = devices;
      state.apps = apps;
      state.active = active;
      if (dropped) state.error = t('CHANGED');
      // Redraw only on real changes, so sliders are not interrupted.
      if (force || dropped || next !== signature) {
        signature = next;
        render();
      }
    } catch (err) {
      showError(err);
    }
  }

  async function toggle() {
    state.busy = true;
    state.error = null;
    renderControls();
    try {
      if (state.active) {
        await window.api.stop();
        state.active = false;
      } else {
        const targets = chosen();
        const levels = Object.fromEntries(targets.map((d) => [d.id, { volume: d.volume, muted: d.muted }]));
        await window.api.start(targets.map((d) => d.id), delaysFor(targets), levels);
        state.active = true;
      }
      state.busy = false;
      await refresh(true);
    } catch (err) {
      state.busy = false;
      await refresh(true);
      showError(err);
    }
  }

  $('devices').addEventListener('pointerdown', (e) => {
    if (e.target.type === 'range') dragging = true;
  });
  for (const type of ['pointerup', 'pointercancel', 'blur']) {
    window.addEventListener(type, () => { dragging = false; });
  }
  $('apps').addEventListener('pointerdown', (e) => {
    if (e.target.type === 'range') dragging = true;
  });
  for (const [id, tab] of [['tabDevices', 'devices'], ['tabApps', 'apps']]) {
    $(id).addEventListener('click', () => {
      state.tab = tab;
      state.error = null;
      render();
      refresh(true);
    });
  }
  $('mixer').addEventListener('click', () => window.api.open('mixer'));
  $('toggle').addEventListener('click', toggle);
  $('showAll').checked = read('showAll', false);
  $('showAll').addEventListener('change', () => { save('showAll', $('showAll').checked); render(); });
  $('theme').addEventListener('click', () => {
    state.theme = state.theme === 'dark' ? 'light' : 'dark';
    save('theme', state.theme);
    render();
  });
  $('lang').addEventListener('click', () => {
    state.lang = state.lang === 'fa' ? 'en' : 'fa';
    save('lang', state.lang);
    state.error = null;
    render();
  });
  const rescan = () => {
    state.error = null;
    return refresh(true, true);
  };
  $('refresh').addEventListener('click', rescan);

  // Colours. The accent comes from the design system or from the device; the theme decides
  // how it must be adjusted to stay readable as text, borders and slider fills.
  const DEFAULT_ACCENT = '#A9DDF5';
  const lum = (hex) => {
    const [r, g, b] = [1, 3, 5].map((i) => {
      const c = parseInt(hex.slice(i, i + 2), 16) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (a, b) => (Math.max(lum(a), lum(b)) + 0.05) / (Math.min(lum(a), lum(b)) + 0.05);
  const mix = (hex, target, amount) => '#' + [1, 3, 5].map((i) => {
    const from = parseInt(hex.slice(i, i + 2), 16);
    const to = parseInt(target.slice(i, i + 2), 16);
    return Math.round(from + (to - from) * amount).toString(16).padStart(2, '0');
  }).join('');
  // The closest colour to `hex` that reaches the contrast `min` against `bg`.
  function readable(hex, bg, min) {
    const target = lum(bg) > 0.5 ? '#000000' : '#ffffff';
    for (let amount = 0; amount <= 1; amount += 0.05) {
      const candidate = mix(hex, target, amount);
      if (contrast(candidate, bg) >= min) return candidate;
    }
    return target;
  }

  function paintColors() {
    const dark = state.theme === 'dark';
    const accent = state.colorMode === 'system' ? state.accent : DEFAULT_ACCENT;
    // Ice Blue turns grey when it is only darkened, so light mode uses a chosen blue of the same hue.
    const ink = !dark && accent === DEFAULT_ACCENT ? '#1F7399' : readable(accent, dark ? '#171A20' : '#F4F6F8', 4.5);
    const dim = (hex) => `rgba(${[1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(', ')}, 0.12)`;
    const root = document.documentElement.style;
    root.setProperty('--accent', accent);
    root.setProperty('--on-accent', contrast(accent, '#08090B') >= contrast(accent, '#F4F6F8') ? '#08090B' : '#F4F6F8');
    root.setProperty('--accent-ink', ink);
    root.setProperty('--accent-soft', dim(ink));
  }

  async function readSystemAccent() {
    if (state.colorMode !== 'system') return;
    const color = await window.api.accent().catch(() => null);
    state.accent = color || DEFAULT_ACCENT;
    paintColors();
  }
  // Picks up changes made while the app is open.
  window.addEventListener('focus', readSystemAccent);
  setInterval(readSystemAccent, 5000);
  $('color').addEventListener('click', async () => {
    state.colorMode = state.colorMode === 'system' ? 'default' : 'system';
    save('colorMode', state.colorMode);
    await readSystemAccent();
    render();
  });

  $('github').addEventListener('click', () => window.api.open('repo'));
  $('download').addEventListener('click', () => window.api.open('releases'));
  $('version').textContent = `v${await window.api.version()}`;
  // Not awaited, so a slow network never delays the device list.
  window.Update.check($('version').textContent).then((version) => {
    state.update = version;
    renderUpdate();
  });

  render();
  readSystemAccent();
  await rescan();
  setInterval(refresh, 3000);
})();
