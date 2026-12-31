# Launch & Marketing Kit (`docs/SHOWCASE.md`)

Ready-to-paste posts to share **HomePod for Windows** and attract users & contributors.

---

## 1. GitHub Topics (Settings → About)
Add these tags so users find the repo via GitHub search:
`windows`, `airplay`, `raop`, `homepod`, `rust`, `wasapi`, `audio-streaming`, `open-source`, `egui`

---

## 2. Hacker News (`Show HN`)
**Title:** `Show HN: HomePod for Windows – Stream PC audio over Wi-Fi in one Rust .exe`

**Text:**
> I built a lightweight, open-source Windows app in pure Rust to stream PC system audio (Spotify, browsers, games, Discord) over local Wi-Fi to AirPlay 1 / RAOP speakers (Shairport Sync, AirPort Express, OwnTone, etc.).
>
> - Single standalone `.exe` (no Electron, Node.js, Python, or installer)
> - WASAPI loopback → Hermite resampler → lock-free ring buffer → ALAC/PCM
> - Zero cloud, zero background telemetry, MIT licensed
> - Honest about AirPlay 2: newer HomePods often reject unauthenticated RAOP with `403`, and the app surfaces that clearly rather than faking support.
>
> Website & download: https://ishanp8761.github.io/homepod-for-windows/
> Source: https://github.com/ishanp8761/homepod-for-windows

---

## 3. Reddit (`r/windows`, `r/rust`, `r/selfhosted`)
**Title:** `I built a tiny open-source Rust app to stream Windows PC audio to AirPlay / RAOP speakers (no Electron, zero telemetry)`

**Body:**
> If you use Shairport Sync, AirPort Express, or OwnTone on your home network and want to stream Windows audio over Wi-Fi without installing iTunes or heavy Electron apps, I made **HomePod for Windows**:
>
> - One standalone `HomePodForWindows.exe` (zero runtimes, portable)
> - Real-time WASAPI loopback + lossless ALAC or PCM L16
> - Windows 11 dark/light UI, system tray, global mute hotkey (`Ctrl+Shift+H`)
> - 100% local Wi-Fi, zero telemetry, MIT licensed
> - Note: modern HomePods requiring AirPlay 2 HAP auth often return `403`, which the app explains honestly.
>
> Download: https://ishanp8761.github.io/homepod-for-windows/
> GitHub: https://github.com/ishanp8761/homepod-for-windows

---

## 4. X / Twitter
> Built **HomePod for Windows** — stream your Windows PC audio wirelessly to AirPlay 1 / RAOP speakers over Wi-Fi.
>
> - One tiny Rust `.exe` (no Electron, no installer)
> - Lossless ALAC + Windows 11 UI
> - Zero telemetry, 100% open-source (MIT)
>
> Try it: https://ishanp8761.github.io/homepod-for-windows/
> Star on GitHub: https://github.com/ishanp8761/homepod-for-windows

---

## v1.5.0+ Highlights

- 8-language Windows installer (`EN`, `ES`, `FR`, `DE`, `RU`, `HI`, `ZH-CN`, `JA`)
- Active maintenance throughout 2027
- v2 roadmap foundation modules (HAP TLV8, multi-room fan-out, DMAP metadata, Linux installers)

## What Makes HomePod for Windows Stand Out
Compared to typical AirPlay utilities, HomePod for Windows ships **zero telemetry**, **zero background runtimes**, **Silence Fast-Bypass** for idle efficiency, a built-in **Sleep Timer** with 30s cosine fade-out, **Safe Max Volume Cap** with per-speaker recall, **live stereo peak/clip metering + 0–100 Stream Health Score**, a **non-blocking TCP/RTSP speaker probe** with offline VPN hints, **one-click redacted support reports**, and **60-language documentation**.
