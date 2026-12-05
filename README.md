<p align="center">
  <img src="build/banner.png" alt="MultiAudio, multi-output audio" width="100%">
</p>

# MultiAudio

[فارسی](README.fa.md)

Play audio through several Bluetooth devices at once.

MultiAudio finds the audio devices connected to your computer, lets you pick the ones you want, and sends the same sound to all of them. It runs on Linux and Windows.

## Features

- **Several outputs at once:** choose any number of connected devices, and they play the same audio together.
- **Per-device controls:** volume, mute, and a delay (0 to 10 seconds, or off) to line up devices with different Bluetooth latency.
- **Per-application control (Linux):** set the volume and mute of each program, and choose which output each program uses.
- **Per-application volume (Windows):** set the volume and mute of each program.
- **Bilingual interface:** English and Persian (فارسی), with full right-to-left layout.
- **Light and dark themes,** with a default accent colour or your system's accent colour.
- **Update check:** when the app opens, it checks GitHub for a newer release (if you are online).

## Downloads

Installers are published on the [Releases](https://github.com/mamsm-dev/MultiAudio/releases) page.

| System | File | Install |
|---|---|---|
| Debian / Ubuntu | `.deb` | `sudo apt install ./MultiAudio-*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./MultiAudio-*.rpm` |
| Arch | `.pkg.tar.zst` | `sudo pacman -U MultiAudio-*.pkg.tar.zst` |
| Other Linux | `.AppImage` | `chmod +x` and run |
| Windows | `.exe` or `.msi` | Run the file |

## How it works

- **Linux:** creates a combined output with `pactl` (`module-combine-sink`) through the Rust core. It works with PulseAudio and PipeWire. The `pactl` tool must be installed (install it yourself when using the AppImage).
- **Delay (Linux):** needs `pw-loopback` from PipeWire.
- **Windows:** captures the default output with WASAPI and plays it on the other selected devices, with a per-device delay buffer.

Bluetooth latency differs between devices, so the sounds may not be perfectly in sync. Use the delay setting to adjust them. The Windows installers are not digitally signed, so Windows may show a warning on first run.

## Development

You need Rust, Node.js, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```bash
npm install
npm run icons
npm run tauri dev
npm test && cargo test --manifest-path src-tauri/Cargo.toml
```

## Releasing

1. Bump `version` in `package.json` and `src-tauri/Cargo.toml`.
2. Write the changes under a `## x.y.z` heading in `CHANGELOG.md`, with both `### English` and `### فارسی` sections. This text becomes the release notes.
3. Push a tag with the same version, for example `v2.2.0`. The workflow builds all installers and creates the release.

## Licence

MIT, see [LICENSE](LICENSE). The fonts Outfit, Plus Jakarta Sans, Vazirmatn and JetBrains Mono are under the SIL Open Font License (see `ui/fonts/licenses`).

Developed by [mamsm-dev](https://github.com/mamsm-dev).
