# HomePod for Windows — WinGet Package Guide (Hausa)

> **Language / Hausa:** `ha` · [English (WinGet Package Guide)](../winget/README.md) · [README](README.ha.md) · 130-Language Parity

## Taƙaice

WinGet manifest notes and SHA-256 verification for Windows. **HomePod for Windows** streams system audio wirelessly over local Wi-Fi to AirPlay 1 / RAOP receivers in a single lightweight Rust binary — zero Electron, zero telemetry, zero ads.

## Fara Cikin Sauri

1. Download the latest `v1.5.0` release from [GitHub Releases](https://github.com/ishanp8761/homepod-for-windows/releases) and verify `SHA256SUMS.txt`.
2. Keep your PC and speaker on the same private Wi-Fi / LAN subnet.
3. Click **Test Connection** to probe TCP + RTSP `OPTIONS` latency before connecting.
4. Choose your speaker under **Speakers** and click **Connect**.

## Sabbin Fasaloli (v1.5.0+)

- **Silence Fast-Bypass:** DSP sleeps (`DSP Idle`) during silence and wakes in 0 ms on the first audible sample.
- **Sleep Timer (30s fade-out):** `Off`, `15m`, `30m`, or `60m` bedtime timer with smooth raised-cosine fade-out.
- **Safe Max Volume Cap:** `10%–100%` ceiling protecting sliders, buttons, and per-speaker saved volumes.
- **Live L/R Level Meter & Health Score:** Lock-free stereo peak bars, `CLIP` indicator, and 0–100 Stream Health Score.
- **Soft-Knee Peak Limiter:** Transparent `tanh` knee above `0.85` preventing digital clipping.
- **1-Click Smart Audio Profiles:** `Flat / Studio`, `Bass Boost`, `Low Latency + Voice Clarity`, and `Movie Night`.
- **Offline VPN/LAN Hints:** Flags public, link-local, or CGNAT/VPN (`100.64.x.x`) targets with zero network calls.
- **One-Click Support Report:** **Copy Support Report** outputs a redacted markdown troubleshooting bundle.

## Sirri da Tsaro

- **100% local Wi-Fi:** No cloud accounts, no background tracking, no ads.
- **Automatic redaction:** **Copy Redacted Logs** and **Copy Support Report** strip IPv4, IPv6, MAC/device IDs, and secret tokens.
- **Troubleshooting note:** Modern HomePod firmware may return `RTSP 403` when HomeKit pairing is required; set Apple Home **Allow Speaker & TV Access** to **Everyone** if available.

## Hausa Documentation Index (14 Suites)

[README](README.ha.md) · [LINUX](LINUX.ha.md) · [FAQ](FAQ.ha.md) · [GETTING_STARTED](GETTING_STARTED.ha.md) · [SHOWCASE](SHOWCASE.ha.md) · [ROADMAP](ROADMAP.ha.md) · [SECURITY](SECURITY.ha.md) · [PRIVACY](PRIVACY.ha.md) · [TERMS](TERMS.ha.md) · [CONTRIBUTING](CONTRIBUTING.ha.md) · [CHANGELOG](CHANGELOG.ha.md) · [LINUX_INSTALLER](LINUX_INSTALLER.ha.md) · [TROUBLESHOOTING](TROUBLESHOOTING.ha.md)
