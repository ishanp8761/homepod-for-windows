# HomePod for Windows — WinGet Package Guide (Bahasa Indonesia)

> **Language / Indonesian:** `id` · [English (WinGet Package Guide)](../winget/README.md) · [README](README.id.md) · 130-Language Parity

## Ringkasan

WinGet manifest notes and SHA-256 verification for Windows. **HomePod for Windows** streams system audio wirelessly over local Wi-Fi to AirPlay 1 / RAOP receivers in a single lightweight Rust binary — zero Electron, zero telemetry, zero ads.

## Mulai Cepat

1. Download the latest `v1.5.0` release from [GitHub Releases](https://github.com/ishanp8761/homepod-for-windows/releases) and verify `SHA256SUMS.txt`.
2. Keep your PC and speaker on the same private Wi-Fi / LAN subnet.
3. Click **Test Connection** to probe TCP + RTSP `OPTIONS` latency before connecting.
4. Choose your speaker under **Speakers** and click **Connect**.

## Fitur Baru (v1.5.0+)

- **Silence Fast-Bypass:** DSP sleeps (`DSP Idle`) during silence and wakes in 0 ms on the first audible sample.
- **Sleep Timer (30s fade-out):** `Off`, `15m`, `30m`, or `60m` bedtime timer with smooth raised-cosine fade-out.
- **Safe Max Volume Cap:** `10%–100%` ceiling protecting sliders, buttons, and per-speaker saved volumes.
- **Live L/R Level Meter & Health Score:** Lock-free stereo peak bars, `CLIP` indicator, and 0–100 Stream Health Score.
- **Soft-Knee Peak Limiter:** Transparent `tanh` knee above `0.85` preventing digital clipping.
- **1-Click Smart Audio Profiles:** `Flat / Studio`, `Bass Boost`, `Low Latency + Voice Clarity`, and `Movie Night`.
- **Offline VPN/LAN Hints:** Flags public, link-local, or CGNAT/VPN (`100.64.x.x`) targets with zero network calls.
- **One-Click Support Report:** **Copy Support Report** outputs a redacted markdown troubleshooting bundle.

## Privasi & Keamanan

- **100% local Wi-Fi:** No cloud accounts, no background tracking, no ads.
- **Automatic redaction:** **Copy Redacted Logs** and **Copy Support Report** strip IPv4, IPv6, MAC/device IDs, and secret tokens.
- **Troubleshooting note:** Modern HomePod firmware may return `RTSP 403` when HomeKit pairing is required; set Apple Home **Allow Speaker & TV Access** to **Everyone** if available.

## Bahasa Indonesia Documentation Index (14 Suites)

[README](README.id.md) · [LINUX](LINUX.id.md) · [FAQ](FAQ.id.md) · [GETTING_STARTED](GETTING_STARTED.id.md) · [SHOWCASE](SHOWCASE.id.md) · [ROADMAP](ROADMAP.id.md) · [SECURITY](SECURITY.id.md) · [PRIVACY](PRIVACY.id.md) · [TERMS](TERMS.id.md) · [CONTRIBUTING](CONTRIBUTING.id.md) · [CHANGELOG](CHANGELOG.id.md) · [LINUX_INSTALLER](LINUX_INSTALLER.id.md) · [TROUBLESHOOTING](TROUBLESHOOTING.id.md)
