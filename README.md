# HomePod for Windows

A lightweight, open-source, standalone Windows desktop application (`HomePodForWindows.exe`) written in pure Rust to wirelessly stream Windows PC system audio (Spotify, browsers, games, Discord, etc.) to AirPlay/RAOP speakers over local Wi-Fi.

- **Zero cloud dependencies, zero telemetry, zero ads**
- **Zero external runtimes** (no Electron, Node.js, Python, or iTunes)
- **Single standalone native Windows binary** with Windows 11 dark/light UI and system tray integration

> **Disclaimer:** "Apple", "HomePod", "HomePod mini", and "AirPlay" are trademarks of Apple Inc. This project is independent open-source software and is **not affiliated with or endorsed by Apple Inc.**

---

## Quick Start (No Setup Required)

1. Go to the [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) page.
2. Download **`HomePodForWindows.exe`** (or the portable `.zip` if you prefer).
3. Double-click **`HomePodForWindows.exe`** — no installer, runtime, or extra software is needed.
4. Make sure your PC and speaker are on the same Wi-Fi network, pick your speaker in the **Speakers** tab, and click **Connect**.
5. *(Optional)* If Windows Firewall blocks audio packets, open the **Windows & Firewall** tab and click the button to allow private-network UDP traffic automatically.

---

## Translations

- [العربية](docs/README.ar.md) · [Čeština](docs/README.cs.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md) · [हिन्दी](docs/README.hi.md) · [Bahasa Indonesia](docs/README.id.md) · [Italiano](docs/README.it.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [Nederlands](docs/README.nl.md) · [Polski](docs/README.pl.md) · [Português](docs/README.pt.md) · [Русский](docs/README.ru.md) · [Svenska](docs/README.sv.md) · [Türkçe](docs/README.tr.md) · [Українська](docs/README.uk.md) · [Tiếng Việt](docs/README.vi.md) · [简体中文](docs/README.zh-CN.md)

---

## Protocol Honesty & Compatibility Matrix

Apple **AirPlay 2** uses proprietary HomeKit Accessory Protocol (HAP) pairing/encryption and FairPlay authentication. Existing open-source AirPlay 2 senders (such as `airplay2-rs` and `owntone-server`) are GPL-licensed, which is incompatible with a single MIT-licensed binary.

In accordance with strict technical honesty, **`v1.1.0` implements a legitimate, pure-Rust AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) sender** without faking AirPlay 2 or inventing custom cryptography.

| Target Device | Protocol | v1.1.0 Status | Notes |
| --- | --- | --- | --- |
| **Shairport Sync** (Linux / Raspberry Pi) | RAOP (AirPlay 1) | Supported | Works directly via mDNS or manual IP (`5000`/`7000`). |
| **AirPort Express** / Legacy AirPlay 1 Speakers | RAOP (AirPlay 1) | Supported | Works directly with ALAC or PCM L16. |
| **OwnTone / AirPlay 1 Receivers** | RAOP (AirPlay 1) | Supported | Standard RTSP/RTP/ALAC handshake. |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **Limited / Auth-Gated** | Modern HomePod firmware typically requires AirPlay 2 HAP pairing and rejects unauthenticated RAOP with `403 Forbidden`. The app explicitly detects and surfaces this error rather than faking support. |
| **HomePod Stereo Pairs / Multi-Room Groups** | AirPlay 2 (PTP + HAP) | Not Supported in v1.1.0 | Requires AirPlay 2 PTP timing & HAP encryption. |

---

## Architecture

```
WASAPI Loopback (eRender)
  -> Format Conversion (F32/I16/I32 + surround downmix -> stereo f32)
  -> Hermite Stereo Resampler (44.1 / 48 kHz)
  -> Lock-Free Bounded SPSC Ring Buffer (zero allocations in audio callback)
  -> Encoder (ALAC via alac-encoder or PCM L16)
  -> RAOP Transport (RTSP TCP control + RTP/UDP audio, NTP sync, retransmit)
```

---

## Setup & Building on Windows

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

The compiled binary is at `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

---

## License

MIT License — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
