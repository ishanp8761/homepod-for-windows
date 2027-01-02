# Changelog

All notable changes to this project will be documented in this file.

## [1.6.0] - 2027-01-01

### Efficiency & Performance
- Replaced per-sample ring buffer loops with contiguous `copy_nonoverlapping` chunk copies (`src/audio/ring_buffer.rs`).
- Skipped flat EQ bands during DSP processing and guarded against `NaN`/`Inf` biquad state poisoning (`src/audio/dsp.rs`).
- Removed heap allocation in `VoiceDucking::is_voice_app` and hoisted smoothing math outside the audio loop (`src/audio/ducking.rs`).
- Hoisted DRC envelope coefficients and sanitized non-finite samples in `drc.rs` and `resampler.rs`.
- Marked pure getters `const`/`#[inline]` in `jitter.rs` and `rtp.rs`, and switched discovery sorting to ASCII case-insensitive comparison.

### Security & Bug Fixes
- Rejected empty or non-ASCII RTSP header names (`src/protocol/rtsp.rs`).
- Rejected shell expansion characters (`%`, `$`, `` ` ``) in Windows Firewall executable paths (`src/platform/firewall.rs`).
- Rejected path separators (`/`, `\`) in Windows Credential Manager keys (`src/platform/credentials.rs`).
- Normalized hostnames before deduplicating remembered speakers (`src/config.rs`).
- Updated `LICENSE` copyright year to `2026-2027`.

## [1.5.0] - 2026-12-28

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
