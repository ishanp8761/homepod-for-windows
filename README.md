# HomePod for Windows

[![CI](https://github.com/ishanp8761/homepod-for-windows/actions/workflows/ci.yml/badge.svg)](https://github.com/ishanp8761/homepod-for-windows/actions/workflows/ci.yml)
[![GitHub Stars](https://img.shields.io/github/stars/ishanp8761/homepod-for-windows?style=flat)](https://github.com/ishanp8761/homepod-for-windows/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/ishanp8761/homepod-for-windows)](https://github.com/ishanp8761/homepod-for-windows/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4.svg)](#quick-start)
[![VirusTotal](https://img.shields.io/badge/VirusTotal-Verify%20Hash-394EFF.svg)](https://www.virustotal.com/gui/home/upload)

**Stream your Windows PC audio wirelessly to AirPlay / RAOP speakers over Wi-Fi — one tiny native `.exe`, zero bloat.**

🌐 **[Website & One-Click Download](https://ishanp8761.github.io/homepod-for-windows/)**

- **Dual AirPlay 2 + AirPlay 1 (RAOP) architecture** — automatic fallback to AirPlay 1 if a speaker rejects AirPlay 2 pairing or only supports RAOP, with per-device manual override
- **Real-time DSP & dynamic sync** — zero-allocation, `NaN`-safe, denormal-free 5-band biquad EQ, L/R channel balance, Night Mode DRC compressor/limiter, Mid/Side stereo widening & crossfeed (with unity bypass), smart voice ducking (Zoom/Teams/Discord, instant enable & live gain updates), smart profiles, live adaptive Wi-Fi jitter buffer (100–3,000 ms with live `jitter_ms` & `retransmits` stats), contiguous `memcpy` ring buffer, and RTP timing (`0x52`/`0x53`) + IEEE 1588 PTP port constants (UDP 319/320)
- **Daily-driver reliability** — self-healing auto-reconnect (unified exponential backoff with DSP settings preserved across reconnects & speaker switches), coalesced volume updates & startup backlog flush for stutter-free control, dual-stack IPv4-first connect fallback, sleep/wake recovery (`WM_POWERBROADCAST`), `NaN`-safe auto-standby silence detector (default 30s), IPv6 support in `--connect` and RAOP URIs, dotted mDNS speaker name preservation, strict `RTSP/1.0`/`1.1` parsing, per-app auto-connect rules & audio routing (WASAPI process loopback on Windows 10 20348+/11 with full-loopback fallback), two-way DACP / hardware media key sync, auto-connect on launch, and full CLI flags (`--connect`, `--daemon`, `--minimized`, `--lang`, `--help`)
- **Unique listener-first controls (zero bloat)** — Silence Fast-Bypass (DSP sleeps during idle audio and wakes in 0 ms), Sleep Timer (15m/30m/60m with smooth 30s raised-cosine fade-out), Safe Max Volume Cap & per-speaker volume recall, live stereo L/R peak meter with clip indicator and 0–100 Stream Health Score, soft-knee peak limiter, 1-click Smart Audio Profile chips (`Flat / Studio`, `Bass Boost`, `Low Latency + Voice Clarity`, `Movie Night`), non-blocking TCP/RTSP `OPTIONS` speaker reachability probe with offline VPN/LAN subnet hints, and one-click redacted markdown Support Report export
- **No installer or runtimes** — pure Rust binary (no Electron, Node.js, Python, or virtual audio cables)
- **Private & hardened by design** — zero cloud, zero background telemetry, zero ads, local Wi-Fi only; volatile credential zeroization, bounded HAP TLV8 / RTSP / mDNS parsers, anti-forging redacted logs preserving UTC timestamps, and XSS-safe `no-referrer` website
- **Transparent & verifiable** — `SHA256SUMS.txt` on every release; verify `v1.5.0` builds on [VirusTotal](https://www.virustotal.com/gui/home/upload) (see [Security & Verification](SECURITY.md#virustotal--sha-256-verification-v150))

> **Disclaimer:** "Apple", "HomePod", "HomePod mini", and "AirPlay" are trademarks of Apple Inc. This project is independent open-source software and is **not affiliated with or endorsed by Apple Inc.**

---

## Quick Start

1. Download **`HomePodForWindows-Setup-v1.5.0-x86_64.exe`** (8-language installer) or standalone **`HomePodForWindows.exe`** from the [website](https://ishanp8761.github.io/homepod-for-windows/) or [Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Run it on the same Wi-Fi network as your speaker. If SmartScreen appears, choose **More info → Run anyway**.
3. Pick your language, select your speaker under **Speakers**, and click **Connect**.

> **Actively maintained throughout 2027:** Expect ongoing bug fixes, latency tuning, dependency upgrades, and security audits.

Guides: [Getting Started](docs/GETTING_STARTED.md) · [FAQ](docs/FAQ.md) · To remove the portable build, delete the `.exe`.

---

## Compatibility

| Device | Protocol | v1.5.0 Status | Notes |
| --- | --- | --- | --- |
| **Shairport Sync** (Linux / Raspberry Pi) | RAOP (AirPlay 1) | Supported | Works via mDNS or manual IP (`5000`/`7000`). |
| **AirPort Express** / AirPlay 1 Speakers | RAOP (AirPlay 1) | Supported | ALAC or PCM L16. |
| **OwnTone / AirPlay 1 Receivers** | RAOP (AirPlay 1) | Supported | Standard RTSP/RTP/ALAC handshake. |
| **Apple HomePod / HomePod mini** (OS 14–18+) | AirPlay 2 (HAP) | **Limited / Auth-Gated** | Often rejects unauthenticated RAOP with `403 Forbidden`; the app reports this clearly. |
| **HomePod Stereo Pairs / Multi-Room** | AirPlay 2 (PTP + HAP) | Not Supported | Requires AirPlay 2 PTP timing & HAP encryption. |

> **Why AirPlay 1 / RAOP?** AirPlay 2 uses proprietary HAP pairing and FairPlay auth; existing open-source AirPlay 2 senders are GPL-licensed, which is incompatible with a single MIT-licensed binary.

---

## Translations

- **130 Languages:** [العربية](docs/README.ar.md) · [Čeština](docs/README.cs.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md) · [हिन्दी](docs/README.hi.md) · [Bahasa Indonesia](docs/README.id.md) · [Italiano](docs/README.it.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [Nederlands](docs/README.nl.md) · [Polski](docs/README.pl.md) · [Português](docs/README.pt.md) · [Русский](docs/README.ru.md) · [Svenska](docs/README.sv.md) · [తెలుగు](docs/README.te.md) · [Türkçe](docs/README.tr.md) · [Українська](docs/README.uk.md) · [Tiếng Việt](docs/README.vi.md) · [简体中文](docs/README.zh-CN.md) · [Afrikaans](docs/README.af.md) · [አማርኛ](docs/README.am.md) · [Azərbaycan](docs/README.az.md) · [Български](docs/README.bg.md) · [বাংলা](docs/README.bn.md) · [Català](docs/README.ca.md) · [Dansk](docs/README.da.md) · [Ελληνικά](docs/README.el.md) · [Eesti](docs/README.et.md) · [فارسی](docs/README.fa.md) · [Suomi](docs/README.fi.md) · [Filipino](docs/README.fil.md) · [ગુજરાતી](docs/README.gu.md) · [Hausa](docs/README.ha.md) · [עברית](docs/README.he.md) · [Hrvatski](docs/README.hr.md) · [Magyar](docs/README.hu.md) · [ქართული](docs/README.ka.md) · [Қазақша](docs/README.kk.md) · [ខ្មែរ](docs/README.km.md) · [ಕನ್ನಡ](docs/README.kn.md) · [Lietuvių](docs/README.lt.md) · [Latviešu](docs/README.lv.md) · [മലയാളം](docs/README.ml.md) · [मराठी](docs/README.mr.md) · [Bahasa Melayu](docs/README.ms.md) · [မြန်မာ](docs/README.my.md) · [नेपाली](docs/README.ne.md) · [Norsk](docs/README.no.md) · [ਪੰਜਾਬੀ](docs/README.pa.md) · [Română](docs/README.ro.md) · [සිංහල](docs/README.si.md) · [Slovenčina](docs/README.sk.md) · [Slovenščina](docs/README.sl.md) · [Српски](docs/README.sr.md) · [Kiswahili](docs/README.sw.md) · [ไทย](docs/README.th.md) · [اردو](docs/README.ur.md) · [Oʻzbekcha](docs/README.uz.md) · [繁體中文](docs/README.zh-TW.md) · [অসমীয়া](docs/README.as.md) · [Беларуская](docs/README.be.md) · [Bosanski](docs/README.bs.md) · [Cebuano](docs/README.ceb.md) · [کوردیی ناوەندی](docs/README.ckb.md) · [Cymraeg](docs/README.cy.md) · [Esperanto](docs/README.eo.md) · [Euskara](docs/README.eu.md) · [Frysk](docs/README.fy.md) · [Gaeilge](docs/README.ga.md) · [Gàidhlig](docs/README.gd.md) · [Galego](docs/README.gl.md) · [ʻŌlelo Hawaiʻi](docs/README.haw.md) · [Hmoob](docs/README.hmn.md) · [Kreyòl ayisyen](docs/README.ht.md) · [Հայերեն](docs/README.hy.md) · [Igbo](docs/README.ig.md) · [Íslenska](docs/README.is.md) · [Basa Jawa](docs/README.jw.md) · [Кыргызча](docs/README.ky.md) · [Latina](docs/README.la.md) · [Lëtzebuergesch](docs/README.lb.md) · [ລາວ](docs/README.lo.md) · [Malagasy](docs/README.mg.md) · [Te Reo Māori](docs/README.mi.md) · [Македонски](docs/README.mk.md) · [Монгол](docs/README.mn.md) · [Malti](docs/README.mt.md) · [Chichewa](docs/README.ny.md) · [ଓଡ଼ିଆ](docs/README.or.md) · [پښتو](docs/README.ps.md) · [Kinyarwanda](docs/README.rw.md) · [سنڌي](docs/README.sd.md) · [chiShona](docs/README.sn.md) · [Soomaali](docs/README.so.md) · [Shqip](docs/README.sq.md) · [Basa Sunda](docs/README.su.md) · [Тоҷикӣ](docs/README.tg.md) · [Yorùbá](docs/README.yo.md) · [isiZulu](docs/README.zu.md) · [Aymar aru](docs/README.ay.md) · [भोजपुरी](docs/README.bho.md) · [Bamanankan](docs/README.bm.md) · [Corsu](docs/README.co.md) · [डोगरी](docs/README.doi.md) · [ދިވެހި](docs/README.dv.md) · [Eʋegbe](docs/README.ee.md) · [Avañe'ẽ](docs/README.gn.md) · [कोंकणी](docs/README.gom.md) · [Ilokano](docs/README.ilo.md) · [Krio](docs/README.kri.md) · [Kurdî](docs/README.ku.md) · [Luganda](docs/README.lg.md) · [Lingála](docs/README.ln.md) · [Mizo ṭawng](docs/README.lus.md) · [मैथिली](docs/README.mai.md) · [ꯃꯩꯇꯩꯂꯣꯟ](docs/README.mni-Mtei.md) · [Sepedi](docs/README.nso.md) · [Afaan Oromoo](docs/README.om.md) · [Runasimi](docs/README.qu.md) · [संस्कृतम्](docs/README.sa.md) · [Gagana Sāmoa](docs/README.sm.md) · [Sesotho](docs/README.st.md) · [ትግርኛ](docs/README.ti.md) · [Türkmençe](docs/README.tk.md) · [Xitsonga](docs/README.ts.md) · [Татарча](docs/README.tt.md) · [ئۇيغۇرچە](docs/README.ug.md) · [isiXhosa](docs/README.xh.md) · [ייִדיש](docs/README.yi.md)

---

## Architecture

```text
WASAPI Loopback (eRender)
  -> Format Conversion (F32/I16/I32 + surround downmix -> stereo f32)
  -> Hermite Stereo Resampler (44.1 / 48 kHz)
  -> Lock-Free Bounded SPSC Ring Buffer
  -> Encoder (ALAC or PCM L16)
  -> RAOP Transport (RTSP TCP control + RTP/UDP audio, NTP sync, retransmit)
```

---

## Build from Source (Windows)

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

Output: `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`.

## Linux Packaging (Experimental v2)

Scripts under `installer/linux/` install or package Linux builds (`x86_64-unknown-linux-gnu`):

```bash
./installer/linux/install.sh        # Install to ~/.local/bin with .desktop entry
./installer/linux/build-deb.sh      # Build .deb package
./installer/linux/build-appimage.sh # Prepare/build AppImage
```

---

## Contributing, Legal & License

Actively maintained — **v2 is coming soon!** If this project helps you, give it a ⭐ on GitHub and share it with fellow Windows + AirPlay users!
- [Contributing](CONTRIBUTING.md) · [Privacy Policy](PRIVACY.md) · [Terms of Use](TERMS.md) · [Security](SECURITY.md)
- MIT License — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

- Linux Guide: [docs/LINUX.md](docs/LINUX.md)
- Technical Audit & Roadmap: [docs/ROADMAP.md](docs/ROADMAP.md)
- `winget` Manifests: [winget/README.md](winget/README.md)
