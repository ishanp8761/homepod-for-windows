# HomePod for Windows — Linux Guide

> **Status:** Experimental v2 foundation (`x86_64-unknown-linux-gnu`).

## Requirements

- 64-bit Linux (`x86_64-unknown-linux-gnu`)
- Rust `1.80+` toolchain (to build from source)
- PipeWire (recommended) or PulseAudio

## Build from Source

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

Uses `appimagetool` when installed; otherwise prepares `dist/HomePodForWindows.AppDir`.

## Audio Backend Notes

The Linux platform helper checks `PIPEWIRE_RUNTIME_DIR` first (PipeWire) and falls back to `PULSE_SERVER` (PulseAudio).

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
