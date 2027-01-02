# Changelog

All notable changes to this project will be documented in this file.

## [1.6.0] - 2027-01-01

### Maintenance & Release
- Bumped package version from `1.5.0` to `1.6.0` (`Cargo.toml`).
- Updated `LICENSE` copyright year to `2026-2027`.
- Verified `origin/main` already contains the 2026-12-30 security, performance, and reliability audit fixes (bulk ring buffer copy, NaN/denormal guards, RTSP/HAP/firewall/credential/autostart hardening, and IPv6/CLI fixes).

## [1.5.0] - 2026-12-28

### Security, Performance & Reliability Audit (2026-12-30)
- **Website & packaging security:** Replaced `innerHTML` with safe DOM nodes and HTTPS GitHub host validation in `website/index.html`, added `no-referrer` and `rel="noopener noreferrer"` across website pages, validated `VERSION` against path traversal/injection in `build-deb.sh`/`build-appimage.sh`, and hardened `install.sh`.
- **Protocol & OS hardening:** Bounded HAP TLV8 decoding (`64 KiB` / `128` items / `16 KiB` values), stripped ASCII control bytes & rejected empty RTSP header keys (reusing line buffers), prevented CRLF log forging & redacted `token`/`secret`/`cookie`, used volatile zeroization for credential buffers, validated autostart & firewall paths against `%`/`$`/`` ` ``/`..`, and capped mDNS discovery at 128 entries while ignoring `port == 0` records.
- **Audio lag & efficiency fixes:** Coalesced rapid `SetVolume` drags on the pipeline thread, cleared stale handshake backlog before streaming, wired live `AdaptiveJitterBuffer` measurements, switched the SPSC ring buffer to contiguous `memcpy` bulk copies, reused `RetransmitBuffer` slots across `FLUSH`, flushed x86 subnormal/denormal float states in biquad EQ & DRC, skipped unused ALAC allocation in PCM mode, added `StereoWidener` unity bypass & `NaN` guards, replaced per-sample `fmod` in `TestToneGenerator`, fixed 4.0/7.1 surround downmix, and avoided per-frame disk writes on latency slider drags.
- **Functional completeness & Windows stability:** Handled Windows COM `RPC_E_CHANGED_MODE` safely & capped WASAPI capture scratch allocation, answered inbound RTP timing requests (`0x52`/`0x53`), reported live `retransmits` stats, tried resolved dual-stack addresses IPv4-first with CSeq checks, wired `--connect`/`--daemon`/`--minimized`/`--lang`/`--help` and `auto_connect_on_launch` (plus UI toggle & full DSP reset), drained queued hotkey presses to stop double-mutes, and normalized DACP paths.

### Bug Fixes & Maintenance (2026-12-30)
- Preserved UTC timestamps (`HH:MM:SSZ`) during IPv6 redaction in exported diagnostics logs (`src/logging.rs`).
- Added bracketed (`[host]:port`, `[host]`) and bare IPv6 support to `--connect` CLI parsing and RAOP socket/RTSP URI formatting (`src/cli.rs`, `src/protocol/raop.rs`).
- Tracked `voice_active` state in `VoiceDucking` so enabling ducking or updating duck gain takes effect immediately (`src/audio/ducking.rs`).
- Guarded biquad EQ, Night Mode DRC, and auto-standby RMS silence detection against `NaN`/`Inf` audio samples (`src/audio/dsp.rs`, `src/audio/drc.rs`, `src/audio/standby.rs`).
- Preserved queued DSP settings across reconnect backoff, unified initial connect backoff via `ReconnectController::next_backoff()`, and exposed live `jitter_ms` in `PipelineStats` (`src/pipeline.rs`).
- Reapplied active UI DSP settings whenever starting a new streaming session (`src/ui/app.rs`).
- Restricted RTSP response parsing to exact `RTSP/1.0` / `RTSP/1.1` versions and preserved dots in discovered mDNS speaker names (`src/protocol/rtsp.rs`, `src/protocol/discovery.rs`).
- Synced `Cargo.lock` to `1.5.0` (removing stale `chrono`/`iana-time-zone` and duplicate `windows-*` entries), gated Windows-only imports/constants for clean Linux `-D warnings` builds, sanitized `NaN` volume and shared latency bounds in `multiroom.rs`, and added `build_remove_mdns_rule_args()` (`src/platform/firewall.rs`).

### Maintenance & Documentation
- Trimmed all 20 translated READMEs under `docs/` (including Telugu and Korean; Tamil removed) to concise, easy-to-read `v1.5.0` guides.
- Marked pure helpers in `src/protocol/airplay2.rs` and `src/audio/per_app.rs` as `const` and `#[inline]`.
- Updated `installer/HomePodForWindows.iss` note for `v1.5.0` concise docs and Private-profile mDNS rule.

### Security & Hardening
- Validated RTSP status codes are in `100..=599` and switched line length accounting to `saturating_add` (`src/protocol/rtsp.rs`).
- Bounded `RetransmitBuffer` capacity to `64..=4096` to prevent memory exhaustion (`src/protocol/rtp.rs`).
- Hardened Windows Firewall rule path validation against shell metacharacters and added `build_add_mdns_rule_args` (`src/platform/firewall.rs`).
- Used checked `u32::try_from` for Windows Credential Manager blob sizing (`src/platform/credentials.rs`).
- Rejected URI delimiter characters (`/`, `\`, `?`, `#`, `@`) in manual speaker hostnames (`src/protocol/discovery.rs`).
- Bounded `audio_ring_buffer` capacity to `64..=4_194_304` samples to prevent allocation panics (`src/audio/ring_buffer.rs`).
- Updated `SECURITY.md`, `README.md`, and `winget/README.md` with `v1.5.0` VirusTotal & SHA-256 verification instructions.

### Added (Dual AirPlay 2 + AirPlay 1 Fallback & Daily-Driver Reliability)
- Added `ProtocolMode` (`Auto`, `ForceAirPlay2`, `ForceAirPlay1`) and `last_working_protocol` persistence per device (`src/config.rs`).
- Added dual AirPlay 2 / AirPlay 1 coordinator with seamless automatic fallback to RAOP (`src/protocol/airplay2.rs`).
- Added Windows `WM_POWERBROADCAST` sleep/wake constants and event mapper (`src/platform/power.rs`).
- Added per-app audio routing types and Windows 10 build 20348+ / Windows 11 WASAPI process loopback fallback logic (`src/audio/per_app.rs`).
- Added `VolumeSyncState` for synchronized hardware volume and media keys (`src/platform/media.rs`).
- Added `AirPlay2GroupDescriptor` and `ClockSyncState` for stereo-pair/multi-room grouping and clock drift compensation (`src/protocol/stereo.rs`).
- Updated Inno Setup installer (`installer/HomePodForWindows.iss`) to `v1.5.0` with automatic Private-profile mDNS UDP `5353` firewall rule and uninstall cleanup.
- Bumped version to `1.5.0` across `Cargo.toml`, `winget/`, `website/`, `.github/workflows/release.yml`, and all 20 translated READMEs.

## [1.2.0] - 2026-12-25
- Multi-language support (EN, ES, FR, DE, RU, HI, ZH-CN, JA) and Inno Setup installer.
- Atomic config saves, RTSP CRLF stripping, and ring buffer `skip()` smoothing.

## [1.1.0] - 2026-12-22
- Windows MSVC/Clippy fixes, `deny.toml`, `PRIVACY.md`, `TERMS.md`, `docs/GETTING_STARTED.md`, and GitHub Pages site.

## [1.0.0] - 2026-12-22
- Initial major release: WASAPI loopback, ALAC/PCM encoding, RAOP (AirPlay 1) streaming, mDNS discovery, tray icon, and Windows 11 UI.

### Competitor-Gap Feature Expansion & 60-Language Documentation (2026-12-31)
- **Silence Fast-Bypass (`src/audio/silence_bypass.rs`):** Skips EQ, DRC, stereo widening, and ducking during idle silence and wakes in 0 ms on the first non-silent sample.
- **Sleep Timer with Smooth Fade-Out (`src/audio/sleep_timer.rs`):** 15m/30m/60m/Off bedtime timer with a raised-cosine 30-second fade-out and clean RAOP teardown on expiry.
- **Safe Max Volume Ceiling (`src/audio/volume_guard.rs`, `src/config.rs`):** Configurable `10%–100%` ceiling preventing accidental full-volume blasts across UI sliders, buttons, and per-speaker recall.
- **Live Stereo Level Meter, Clip Detector & Health Score (`src/audio/meter.rs`):** Lock-free `AtomicStereoMeter` driving live L/R bars, `CLIP` badge, and a 0–100 Stream Health Score in the UI.
- **Soft-Knee Peak Limiter (`src/audio/converter.rs`):** Transparent `tanh` knee above `0.85` preventing harsh digital clipping when EQ or stereo widening boosts peaks.
- **1-Click Smart Audio Profile Chips (`src/profiles.rs`, `src/ui/app.rs`):** Exposed `Flat / Studio`, `Bass Boost`, `Low Latency + Voice Clarity`, and `Movie Night` directly in the collapsible DSP drawer.
- **Async Speaker Reachability Probe & Offline VPN Hints (`src/protocol/probe.rs`, `src/protocol/network.rs`):** Non-blocking TCP + RTSP `OPTIONS` probe reporting RTT ms, RAOP readiness, or AirPlay 2 `401`/`403` auth gating, paired with local RFC1918/CGNAT/link-local subnet hints.
- **Per-Speaker Volume Recall & Redacted Support Report (`src/config.rs`, `src/logging.rs`):** Persists `preferred_volume` per speaker and generates a privacy-redacted markdown bundle via **Copy Support Report**.
- **60-Language Documentation:** Expanded all 13 documentation suites to 60 popular world languages (20 existing + 40 new).
