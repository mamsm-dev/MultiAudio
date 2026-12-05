# MultiAudio

پخش همزمان صدا روی چند دستگاه بلوتوثی. Play audio through several Bluetooth devices at once.

## دانلود
خروجی‌ها در تب **Actions** (بخش Artifacts) ساخته می‌شوند. با پوش کردن تگی مثل `v1.0.0` یک Release هم ساخته می‌شود.

| سیستم | فایل | نصب |
|---|---|---|
| Debian / Ubuntu | `.deb` | `sudo apt install ./MultiAudio-*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./MultiAudio-*.rpm` |
| Arch | `.pkg.tar.zst` | `sudo pacman -U MultiAudio-*.pkg.tar.zst` |
| سایر توزیع‌ها | `.AppImage` | `chmod +x` و اجرا |
| Windows | `.exe` یا `.msi` | اجرای فایل |

برنامه هنگام باز شدن، آخرین Release را بررسی می‌کند. برای انتشار نسخه جدید: عدد `version` در `package.json` را بالا ببرید و تگ هم‌نام آن را پوش کنید.

پیش از زدن تگ، تغییرات نسخه را زیر عنوان `## x.y.z` در `CHANGELOG.md` بنویسید؛ همان متن توضیحات Release می‌شود (هر دو بخش `### English` و `### فارسی` لازم‌اند).

## نحوه کار
- **لینوکس:** با `pactl` یک خروجی ترکیبی (`module-combine-sink`) از داخل هسته Rust می‌سازد. روی PulseAudio و PipeWire. بسته `pactl` لازم است (برای AppImage خودتان نصب کنید).
- **برنامه‌ها:** صدای هر برنامه جدا تنظیم می‌شود؛ انتخاب خروجی هر برنامه فقط در لینوکس.
- **تأخیر:** برای هر دستگاه عددی بین ۰ تا ۱۰ ثانیه، با امکان غیرفعال کردن. در لینوکس به `pw-loopback` (PipeWire) نیاز دارد.
- **ویندوز:** صدای خروجی پیش‌فرض را با WASAPI دریافت و روی دستگاه‌های دیگر پخش می‌کند؛ برای هماهنگی، تأخیر هر دستگاه قابل تنظیم است.

تأخیر بلوتوث بین دستگاه‌ها فرق دارد و ممکن است صداها کاملاً همزمان نباشند. فایل‌های ویندوز امضای دیجیتال ندارند.

## توسعه
Rust، Node.js و [پیش‌نیازهای Tauri](https://tauri.app/start/prerequisites/) لازم است.

```bash
npm install
npm run icons
npm run tauri dev
npm test && cargo test --manifest-path src-tauri/Cargo.toml
```

## مجوز
MIT — فایل `LICENSE`. فونت‌های Outfit، Plus Jakarta Sans، وزیرمتن و JetBrains Mono با مجوز OFL هستند (`ui/fonts/licenses`).
