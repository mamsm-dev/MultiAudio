const messages = {
  en: {
    title: 'MultiAudio — one sound, every speaker',
    description: 'Play audio through several Bluetooth devices at once on Linux and Windows.',
    features: 'Features',
    download: 'Download',
    heroTitle: 'One sound, every speaker',
    heroText: 'MultiAudio finds the Bluetooth devices connected to your laptop and plays audio through all the ones you choose. Free, for Linux and Windows.',
    otherLanguage: 'فارسی',
    toLight: 'Switch to light mode',
    toDark: 'Switch to dark mode',
    screenshot: 'MultiAudio playing on two Bluetooth devices',
    featureList: [
      ['Several devices at once', 'Pick two or more outputs and start playing on all of them.'],
      ['Control each device', 'Separate volume, mute and a delay of up to 10 seconds.'],
      ['Control each program', 'Set the volume of every app. On Linux you can also choose its output.'],
      ['Matches your system', 'Follows your accent colour, with dark and light modes.'],
      ['English and Persian', 'A complete right-to-left layout for Persian.'],
      ['Small and native', 'Built with Rust and Tauri. Installers are about 2 MB (AppImage is larger).'],
    ],
    downloadTitle: 'Download MultiAudio',
    latest: 'Latest version',
    allReleases: 'All releases',
    notesTitle: 'Good to know',
    notes: [
      'Linux needs pactl (PulseAudio or PipeWire). Per-device delay also needs pw-loopback.',
      'Windows installers are not code-signed, so SmartScreen may show a warning.',
      'Bluetooth devices have different latencies; use delay to line them up.',
    ],
    developer: 'Developer',
  },
  fa: {
    title: 'MultiAudio — یک صدا، همه بلندگوها',
    description: 'پخش هم‌زمان صدا روی چند دستگاه بلوتوثی در لینوکس و ویندوز.',
    features: 'امکانات',
    download: 'دانلود',
    heroTitle: 'یک صدا، همه بلندگوها',
    heroText: 'MultiAudio دستگاه‌های بلوتوثی متصل به لپ‌تاپ را پیدا می‌کند و صدا را روی همه دستگاه‌هایی که انتخاب کنید پخش می‌کند. رایگان، برای لینوکس و ویندوز.',
    otherLanguage: 'English',
    toLight: 'تغییر به حالت روشن',
    toDark: 'تغییر به حالت تیره',
    screenshot: 'برنامه MultiAudio در حال پخش روی دو دستگاه بلوتوثی',
    featureList: [
      ['چند دستگاه هم‌زمان', 'دو یا چند خروجی انتخاب کنید و روی همه آن‌ها پخش کنید.'],
      ['کنترل هر دستگاه', 'صدای جداگانه، بی‌صدا و تأخیر تا ۱۰ ثانیه.'],
      ['کنترل هر برنامه', 'صدای هر برنامه را تنظیم کنید. در لینوکس خروجی آن را هم انتخاب کنید.'],
      ['هماهنگ با سیستم', 'رنگ سیستم‌عامل را می‌گیرد و حالت تیره و روشن دارد.'],
      ['فارسی و انگلیسی', 'چینش کامل راست‌به‌چپ برای فارسی.'],
      ['کم‌حجم و بومی', 'ساخته‌شده با Rust و Tauri. حجم نصب‌کننده‌ها حدود ۲ مگابایت است (AppImage بزرگ‌تر است).'],
    ],
    downloadTitle: 'دانلود MultiAudio',
    latest: 'آخرین نسخه',
    allReleases: 'همه نسخه‌ها',
    notesTitle: 'خوب است بدانید',
    notes: [
      'لینوکس به pactl نیاز دارد (PulseAudio یا PipeWire). تأخیر هر دستگاه به pw-loopback هم نیاز دارد.',
      'نصب‌کننده‌های ویندوز امضای دیجیتال ندارند و ممکن است SmartScreen هشدار دهد.',
      'تأخیر دستگاه‌های بلوتوثی متفاوت است؛ برای هماهنگ کردن آن‌ها از «تأخیر» استفاده کنید.',
    ],
    developer: 'توسعه‌دهنده',
  },
}

export type Lang = keyof typeof messages

export function useLang() {
  // English is the default; a saved choice is applied after hydration.
  const lang = useState<Lang>('lang', () => 'en')
  const t = computed(() => messages[lang.value])

  const toggle = () => {
    lang.value = lang.value === 'en' ? 'fa' : 'en'
    try { localStorage.setItem('lang', lang.value) } catch {}
  }

  const restore = () => {
    try { if (localStorage.getItem('lang') === 'fa') lang.value = 'fa' } catch {}
  }

  return { lang, t, toggle, restore }
}
