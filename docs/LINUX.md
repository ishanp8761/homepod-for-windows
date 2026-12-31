# HomePod for Windows — Linux Guide

> **Status:** Experimental v2 foundation (`x86_64-unknown-linux-gnu`).

## Requirements

- 64-bit Linux (`x86_64-unknown-linux-gnu`)
- Rust `1.80+` toolchain (to build from source)
- PipeWire (recommended) or PulseAudio
- System development headers for `eframe`, `tray-icon`, and `global-hotkey` (Debian/Ubuntu):
  ```bash
  sudo apt-get install libglib2.0-dev libgtk-3-dev libatk1.0-dev libpango1.0-dev libgdk-pixbuf-2.0-dev libcairo2-dev libsoup-3.0-dev libxdo-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
  ```

## Build from Source

Linux builds cleanly with `cargo clippy --all-targets -- -D warnings` (Windows-only imports and registry constants are `#[cfg(target_os = "windows")]`-gated).

```bash
cargo build --release --target x86_64-unknown-linux-gnu
```

## Install Locally (`install.sh`)

```bash
./installer/linux/install.sh
```

Installs the binary to `~/.local/bin/HomePodForWindows` and adds the `.desktop` entry to `~/.local/share/applications/`.

## Build a `.deb` Package

```bash
./installer/linux/build-deb.sh
```

## Build an `AppImage`

```bash
./installer/linux/build-appimage.sh
```

Uses `appimagetool` when installed; otherwise prepares `dist/HomePodForWindows.AppDir`. Both `build-deb.sh` and `build-appimage.sh` strictly validate `VERSION` strings (`[0-9A-Za-z._~+-]+`, no `..`), and `install.sh` verifies both the binary and `.desktop` file before installing.

## Audio Backend Notes

The Linux platform helper checks `PIPEWIRE_RUNTIME_DIR` first (PipeWire) and falls back to `PULSE_SERVER` (PulseAudio). The non-Windows audio fallback loop paces packets by exact target sample rate (`44.1` / `48 kHz`) to avoid buffer underruns.

## Configuration Path

Settings are stored locally under `~/.config/HomePodForWindows/config.toml` with zero telemetry.

## Uninstall

```bash
rm -f ~/.local/bin/HomePodForWindows ~/.local/share/applications/homepod-for-windows.desktop
```

## Troubleshooting

- Ensure your PC and AirPlay/RAOP speaker share the same local Wi-Fi network.
- Allow inbound UDP `5353` (mDNS) if a local firewall (`ufw`/`firewalld`) is active.
- Modern HomePod / AirPlay 2 firmware may reject unauthenticated RAOP with `403 Forbidden`.

## Translations

[ar](LINUX.ar.md) · [cs](LINUX.cs.md) · [de](LINUX.de.md) · [es](LINUX.es.md) · [fr](LINUX.fr.md) · [hi](LINUX.hi.md) · [it](LINUX.it.md) · [ja](LINUX.ja.md) · [ko](LINUX.ko.md) · [nl](LINUX.nl.md) · [pl](LINUX.pl.md) · [pt](LINUX.pt.md) · [ru](LINUX.ru.md) · [tr](LINUX.tr.md) · [zh-CN](LINUX.zh-CN.md)
