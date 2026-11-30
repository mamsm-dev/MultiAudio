'use strict';
// Calls into the Rust core.
window.api = (() => {
  const { invoke } = window.__TAURI__.core;
  return {
    platform: () => invoke('platform'),
    version: () => invoke('version'),
    accent: () => invoke('accent'),
    open: (page) => invoke('open_page', { page }),
    list: (rescan = false) => invoke('list', { rescan }),
    start: (ids, delays, levels = {}) => invoke('start', { ids, delays, levels }),
    stop: () => invoke('stop'),
    volume: (id, value) => invoke('volume', { id, value }),
    mute: (id, muted) => invoke('mute', { id, muted }),
    delay: (id, seconds) => invoke('delay', { id, seconds }),
    apps: () => invoke('apps'),
    appVolume: (id, value) => invoke('app_volume', { id, value }),
    appMute: (id, muted) => invoke('app_mute', { id, muted }),
    appOutput: (id, output) => invoke('app_output', { id, output }),
  };
})();
