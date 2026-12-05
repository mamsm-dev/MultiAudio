const messages = {
  en: {
    title: 'MultiAudio — Simultaneous audio output on multiple devices',
    description: 'MultiAudio is a free application for Linux and Windows that plays audio through several Bluetooth devices simultaneously.',
    features: 'Features',
    how: 'How it works',
    kickers: ['Overview', 'Workflow', 'Get started'],
    download: 'Download',
    badge: 'Free application for Linux and Windows',
    heroTitle: 'Simultaneous audio output',
    heroAccent: 'across multiple devices',
    heroText: 'MultiAudio detects the Bluetooth devices connected to your computer and enables audio playback through all selected devices at the same time.',
    source: 'View source code',
    otherLanguage: 'فارسی',
    toLight: 'Switch to light mode',
    toDark: 'Switch to dark mode',
    screenshot: 'The MultiAudio application playing audio on two Bluetooth devices',
    featuresText: 'A complete set of tools for managing audio output.',
    featureList: [
      ['Multi-device playback', 'Select two or more output devices and play audio through all of them simultaneously.'],
      ['Per-device control', 'Adjust volume, mute, and a delay of up to 10 seconds for each device independently.'],
      ['Per-application control', 'Adjust the volume of each application. On Linux, the output device can also be assigned per application.'],
      ['System integration', 'The interface adopts the accent colour of the operating system and offers dark and light modes.'],
      ['Bilingual interface', 'Available in English and Persian, with full right-to-left support.'],
      ['Lightweight design', 'Developed with Rust and Tauri. Installation packages are approximately 2 MB, excluding the AppImage.'],
    ],
    steps: [
      ['Connect your devices', 'Pair and connect your Bluetooth devices through the operating system settings.'],
      ['Select the outputs', 'Open MultiAudio and select the devices on which audio should be played.'],
      ['Start playback', 'Start simultaneous playback, then adjust volume and delay as required.'],
    ],
    downloadTitle: 'Download MultiAudio',
    downloadText: 'Choose the package that matches your operating system.',
    latest: 'Latest version',
    allReleases: 'View all releases',
    notesTitle: 'Important information',
    notes: [
      'On Linux, pactl (PulseAudio or PipeWire) is required. Per-device delay additionally requires pw-loopback.',
      'The Windows installers are not code-signed; Microsoft Defender SmartScreen may therefore display a warning.',
      'Latency differs between Bluetooth devices. The delay setting can be used to synchronise them.',
    ],
    developer: 'Developer',
    license: 'Licensed under the',
  },
  fa: {
    title: 'MultiAudio — پخش هم‌زمان صدا روی چند دستگاه',
    description: 'MultiAudio برنامه‌ای رایگان برای لینوکس و ویندوز است که صدا را به‌صورت هم‌زمان از طریق چند دستگاه بلوتوثی پخش می‌کند.',
    features: 'امکانات',
    how: 'روش استفاده',
    kickers: ['نمای کلی', 'مراحل کار', 'شروع کار'],
    download: 'دانلود',
    badge: 'برنامه رایگان برای لینوکس و ویندوز',
    heroTitle: 'پخش هم‌زمان صدا',
    heroAccent: 'بر روی چند دستگاه',
    heroText: 'MultiAudio دستگاه‌های بلوتوثی متصل به رایانه را شناسایی می‌کند و امکان پخش هم‌زمان صدا از طریق تمامی دستگاه‌های انتخاب‌شده را فراهم می‌سازد.',
    source: 'مشاهده کد منبع',
    otherLanguage: 'English',
    toLight: 'تغییر به حالت روشن',
    toDark: 'تغییر به حالت تیره',
    screenshot: 'برنامه MultiAudio در حال پخش صدا روی دو دستگاه بلوتوثی',
    featuresText: 'مجموعه‌ای کامل از ابزارها برای مدیریت خروجی صدا.',
    featureList: [
      ['پخش روی چند دستگاه', 'دو یا چند دستگاه خروجی را انتخاب کنید تا صدا به‌صورت هم‌زمان از همه آن‌ها پخش شود.'],
      ['کنترل مستقل دستگاه‌ها', 'میزان صدا، بی‌صدا کردن و تأخیر تا ۱۰ ثانیه برای هر دستگاه به‌طور جداگانه قابل تنظیم است.'],
      ['کنترل برنامه‌ها', 'میزان صدای هر برنامه قابل تنظیم است. در لینوکس می‌توان دستگاه خروجی هر برنامه را نیز تعیین کرد.'],
      ['هماهنگی با سیستم‌عامل', 'رابط کاربری از رنگ اصلی سیستم‌عامل استفاده می‌کند و دارای حالت تیره و روشن است.'],
      ['رابط دوزبانه', 'به دو زبان فارسی و انگلیسی با پشتیبانی کامل از چینش راست‌به‌چپ ارائه می‌شود.'],
      ['طراحی سبک', 'با Rust و Tauri توسعه یافته است. حجم بسته‌های نصب، به‌جز AppImage، حدود ۲ مگابایت است.'],
    ],
    steps: [
      ['اتصال دستگاه‌ها', 'دستگاه‌های بلوتوثی را از طریق تنظیمات سیستم‌عامل جفت و متصل کنید.'],
      ['انتخاب خروجی‌ها', 'برنامه MultiAudio را اجرا کنید و دستگاه‌های مورد نظر برای پخش را انتخاب نمایید.'],
      ['آغاز پخش', 'پخش هم‌زمان را آغاز کنید و در صورت نیاز میزان صدا و تأخیر را تنظیم نمایید.'],
    ],
    downloadTitle: 'دانلود MultiAudio',
    downloadText: 'بسته متناسب با سیستم‌عامل خود را انتخاب کنید.',
    latest: 'آخرین نسخه',
    allReleases: 'مشاهده همه نسخه‌ها',
    notesTitle: 'نکات مهم',
    notes: [
      'در لینوکس وجود pactl (متعلق به PulseAudio یا PipeWire) الزامی است. قابلیت تأخیر به pw-loopback نیز نیاز دارد.',
      'نصب‌کننده‌های ویندوز فاقد امضای دیجیتال هستند؛ از این‌رو ممکن است Microsoft Defender SmartScreen هشدار نمایش دهد.',
      'میزان تأخیر دستگاه‌های بلوتوثی با یکدیگر متفاوت است و می‌توان با تنظیم تأخیر آن‌ها را هماهنگ کرد.',
    ],
    developer: 'توسعه‌دهنده',
    license: 'منتشر شده با مجوز',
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
