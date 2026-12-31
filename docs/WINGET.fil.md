# HomePod for Windows — WinGet Package Guide (Filipino)

> **Language / Filipino:** `fil` · [English (WinGet Package Guide)](../winget/README.md) · [README](README.fil.md) · 130-Language Parity

## Buod

WinGet manifest notes and SHA-256 verification for Windows. **HomePod for Windows** streams system audio wirelessly over local Wi-Fi to AirPlay 1 / RAOP receivers in a single lightweight Rust binary — zero Electron, zero telemetry, zero ads.

## Mabilis na Simula

1. Download the latest `v1.5.0` release from [GitHub Releases](https://github.com/ishanp8761/homepod-for-windows/releases) and verify `SHA256SUMS.txt`.
2. Keep your PC and speaker on the same private Wi-Fi / LAN subnet.
3. Click **Test Connection** to probe TCP + RTSP `OPTIONS` latency before connecting.
4. Choose your speaker under **Speakers** and click **Connect**.

## Mga Bagong Tampok (v1.5.0+)

- **Silence Fast-Bypass:** DSP sleeps (`DSP Idle`) during silence and wakes in 0 ms on the first audible sample.
- **Sleep Timer (30s fade-out):** `Off`, `15m`, `30m`, or `60m` bedtime timer with smooth raised-cosine fade-out.
- **Safe Max Volume Cap:** `10%–100%` ceiling protecting sliders, buttons, and per-speaker saved volumes.
- **Live L/R Level Meter & Health Score:** Lock-free stereo peak bars, `CLIP` indicator, and 0–100 Stream Health Score.
- **Soft-Knee Peak Limiter:** Transparent `tanh` knee above `0.85` preventing digital clipping.
- **1-Click Smart Audio Profiles:** `Flat / Studio`, `Bass Boost`, `Low Latency + Voice Clarity`, and `Movie Night`.
- **Offline VPN/LAN Hints:** Flags public, link-local, or CGNAT/VPN (`100.64.x.x`) targets with zero network calls.
- **One-Click Support Report:** **Copy Support Report** outputs a redacted markdown troubleshooting bundle.

## Privacy at Seguridad

- **100% local Wi-Fi:** No cloud accounts, no background tracking, no ads.
- **Automatic redaction:** **Copy Redacted Logs** and **Copy Support Report** strip IPv4, IPv6, MAC/device IDs, and secret tokens.
- **Troubleshooting note:** Modern HomePod firmware may return `RTSP 403` when HomeKit pairing is required; set Apple Home **Allow Speaker & TV Access** to **Everyone** if available.

## Filipino Documentation Index (14 Suites)

[README](README.fil.md) · [LINUX](LINUX.fil.md) · [FAQ](FAQ.fil.md) · [GETTING_STARTED](GETTING_STARTED.fil.md) · [SHOWCASE](SHOWCASE.fil.md) · [ROADMAP](ROADMAP.fil.md) · [SECURITY](SECURITY.fil.md) · [PRIVACY](PRIVACY.fil.md) · [TERMS](TERMS.fil.md) · [CONTRIBUTING](CONTRIBUTING.fil.md) · [CHANGELOG](CHANGELOG.fil.md) · [LINUX_INSTALLER](LINUX_INSTALLER.fil.md) · [TROUBLESHOOTING](TROUBLESHOOTING.fil.md)
