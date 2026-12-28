# Changelog

All notable changes to this project will be documented in this file.

## [1.5.0] - 2026-12-28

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
- Bumped version to `1.5.0` across `Cargo.toml`, `winget/`, `website/`, `.github/workflows/release.yml`, and all 19 translated READMEs.

## [Unreleased]

### Fixed (Audit & Hardening)
- Added `ReconnectPolicy::should_retry` to prevent unbounded reconnect loops (`src/platform/power.rs`).
- Capped DMAP metadata field lengths at `1024` bytes on UTF-8 boundaries (`src/platform/media.rs`).
- Aligned odd-length slices in `apply_channel_role` (`src/audio/converter.rs`).
- Guarded `AppConfig::remember_device` against blank hosts and port `0` (`src/config.rs`).

### Added (winget & Reliability Helpers)
- Added ready-to-submit `winget` manifest YAML files under `winget/` using the verified `v1.2.0` release SHA256 digest.
- Added `ReconnectPolicy` exponential backoff helper with unit tests (`src/platform/power.rs`).
- Added `MediaKeyAction` DACP command mapping helper with unit tests (`src/platform/media.rs`).
- Added `AppSessionInfo` metadata struct (`src/audio/source.rs`) and `FirewallRuleStatus` helper (`src/platform/firewall.rs`).

### Added (Zero-Config, Stereo Routing & Honest Audit)
- Automated scoped Private-profile inbound UDP firewall rule registration and uninstall cleanup in `installer/HomePodForWindows.iss`.
- Added `StereoChannelRole` and `apply_channel_role` L/R dual-mono splitter (`src/audio/converter.rs`) with unit tests.
- Added `SyncProtocol` and `StereoPairRoute` (`src/protocol/stereo.rs`) and `VirtualEndpointSpec` (`src/platform/endpoint.rs`).
- Added `docs/ROADMAP.md` honestly documenting current limitations for AirPlay 2 PTP/IEEE 1588 and native Windows 11 `IMMDevice` virtual drivers.

### Added (v2 Roadmap Foundation)
- Added HAP TLV8 encoder/decoder and transient pairing state machine primitives (`src/protocol/hap.rs`).
- Added multi-room `SharedEncodedFrame` (`Arc<[u8]>`) fan-out and `MultiRoomTarget` with per-speaker volume and latency offsets (`src/protocol/multiroom.rs`).
- Added `AudioSourceMode` for system vs per-application loopback capture (`src/audio/source.rs`).
- Added `MediaMetadata` and DMAP/DAAP payload encoding for RTSP `SET_PARAMETER` (`src/platform/media.rs`).
- Added cross-platform `SystemEvent` lifecycle enum for sleep/wake, network, and audio device changes (`src/platform/power.rs`).
- Added Linux platform module (`src/platform/linux.rs`) and packaging scripts under `installer/linux/` (`.desktop`, `install.sh`, `build-deb.sh`, `build-appimage.sh`).
- Added `remembered_devices`, `auto_connect_on_launch`, and per-speaker `latency_offset_ms` in `src/config.rs`.
- Added collapsible **Stream Details (v2 Diagnostics)** drawer in `Diagnostics & Logs` (`src/ui/app.rs`) and `jitter_ms`/`retransmits` fields in `PipelineStats` (`src/pipeline.rs`).
- Added `x86_64-unknown-linux-gnu` target to `deny.toml`.

### Added
- Added quick `-` / `+` 5% volume step buttons (`Speakers`), **Reset Audio Defaults** (`Audio & Latency`), and **Clear Logs** (`Diagnostics & Logs`).
- Added `AppConfig::nudge_volume`, `AppConfig::reset_audio_defaults`, and `logging::clear_logs` helpers with unit tests.
- Documented active maintenance commitment throughout 2027 in `README.md` and `website/index.html`.

### Fixed
- Guarded against zero `block_align` in the Windows WASAPI loopback capture loop (`src/audio/wasapi.rs`).
- Validated RTP v2 header bits in `parse_resend_request` and avoided buffer churn in `RetransmitBuffer::store` (`src/protocol/rtp.rs`).
- Set bounded UDP write timeouts (`200 ms`) and capped per-frame retransmit servicing (`src/protocol/raop.rs`).

### Changed
- Tightened packet pacing sleep cap from `5 ms` to `2 ms` for lower jitter (`src/pipeline.rs`).
- Preallocated `Vec` capacity in `logging::recent_lines()` (`src/logging.rs`).
- Enabled multi-threaded LZMA2 compression and `UninstallDisplayIcon` in `installer/HomePodForWindows.iss`.
- Logged active `rustc` / `cargo` versions in `.github/workflows/ci.yml` and raised MSRV `rust-version` to `1.80` in `Cargo.toml`.

## [1.2.0] - 2026-12-25

### Added
- Added multi-language support (`src/i18n.rs`) and in-app language selector for English, Spanish (`Español`), French (`Français`), German (`Deutsch`), Russian (`Русский`), Hindi (`हिन्दी`), Simplified Chinese (`简体中文`), and Japanese (`日本語`).
- Added Windows system font fallback loader (`src/ui/theme.rs`) for crisp Hindi, Chinese, and Japanese rendering (`Nirmala UI`, `Microsoft YaHei`, `Yu Gothic`, `Meiryo`, `SimHei`) without bloating the binary.
- Added Inno Setup multi-language installer (`installer/HomePodForWindows.iss`) with custom `Hindi.isl` and `ChineseSimplified.isl` language packs; passes `--lang <code>` on launch so the installer choice carries straight into the app.
- Added `--lang <code>` CLI argument handling in `src/main.rs` and persisted `language` field in `src/config.rs`.
- Added unit tests for RTSP invalid `Content-Length`/unterminated headers, ring buffer `skip()`, credential key control-character rejection, manual hostname length limit, and i18n language code roundtrips.

### Fixed
- Stripped `\r`/`\n` from RTSP `method` and `uri` in `src/protocol/rtsp.rs`, enforced header terminator check, and rejected invalid `Content-Length` values.
- Reset stale `overruns` and `underruns` counters on `StreamingPipeline::start()`, replaced full `clear()` on backlog overflow with smooth `skip()`, and preserved pending volume/latency commands during reconnect backoff (`src/pipeline.rs`, `src/audio/ring_buffer.rs`).
- Used atomic temp-file write and rename in `AppConfig::save_to_path` (`src/config.rs`) to avoid corrupting `config.toml` on crash.
- Hidden `netsh` console window flash on Windows GUI builds via `CREATE_NO_WINDOW` (`src/platform/firewall.rs`).
- Rejected control characters in `credentials::target_name` (`src/platform/credentials.rs`).
- Enforced 255-character limit on manual speaker hostnames (`src/protocol/discovery.rs`).
- Used `wrapping_add(1)` for RTSP `CSeq` counter (`src/protocol/raop.rs`).
- Fixed `.github/workflows/release.yml` to pass `tag_name` to `softprops/action-gh-release@v3` on `workflow_dispatch` and compile/upload the multi-language Windows installer.

### Changed
- Added fast-path stereo conversion using `chunks_exact` (`src/audio/converter.rs`) and direct slice indexing inside the Hermite resampler loop (`src/audio/resampler.rs`).
- Updated `Cargo.toml`, `Cargo.lock`, `src/protocol/raop.rs`, `src/ui/app.rs`, `README.md`, and `website/index.html` to `v1.2.0`.

## [1.1.0] - 2026-12-22

### Added
- Added `docs/SHOWCASE.md` launch post templates (GitHub topics, Hacker News, Reddit, and X/Twitter).
- Added inline SVG favicons to `website/index.html`, `website/privacy.html`, and `website/terms.html`.
- Added unit tests for RTSP CRLF header-injection stripping (`src/protocol/rtsp.rs`) and case-insensitive HomePod classification (`src/protocol/discovery.rs`).
- Added beginner-friendly `docs/GETTING_STARTED.md` guide covering download, SmartScreen first launch, speaker setup, latency tips, and clean uninstall.
- Added `PRIVACY.md`, `TERMS.md`, `website/privacy.html`, and `website/terms.html` (linked from `website/index.html`, `website/sitemap.xml`, `README.md`, `SECURITY.md`, `CONTRIBUTING.md`, and `docs/FAQ.md`).
- Added in-app **Updates** card in `Diagnostics & Logs` with a **Check for Updates** button (opens official GitHub Releases in the browser — zero background telemetry) and active-maintenance / v2 notice.
- Added `.github/dependabot.yml` for weekly Cargo and GitHub Actions updates.
- Added `workflow_dispatch`, normalized ZIP tag names, and bundled `GETTING_STARTED.md`, `FAQ.md`, `PRIVACY.md`, and `TERMS.md` in `.github/workflows/release.yml`.
- Added `homepage` and `documentation` URLs in `Cargo.toml` and GitHub Stars badge in `README.md`.

### Fixed
- Removed stale `chrono` entry and documented `epaint_default_fonts` licenses in `THIRD_PARTY_NOTICES.md`.
- Added scoped `cargo-deny` license exception for `epaint_default_fonts` (`OFL-1.1` and `LicenseRef-UFL-1.0`) and removed unused license allowances from `deny.toml`.
- Matched removed mDNS services in `src/protocol/discovery.rs` by exact instance name instead of substring to avoid evicting unrelated speakers.
- Zeroed temporary secret heap buffer after `CredWriteW` and enforced Windows Credential Manager's 2560-byte blob limit in `src/platform/credentials.rs`.
- Explicitly checked `KSDATAFORMAT_SUBTYPE_PCM` for `WAVE_FORMAT_EXTENSIBLE` streams in `src/audio/wasapi.rs` to prevent decoding non-PCM bitstreams as noise.
- Used `CARGO_PKG_VERSION` for RTSP `User-Agent`, startup log version, and updated stale `v0.1.0` strings in `raop.rs` and `app.rs`.

### Changed
- Extracted `DEFAULT_HOTKEY` constant in `src/config.rs`.
- Verified zero background telemetry across the entire codebase; renamed UI label to **Live Pipeline Stats (Local Only)**.
- Improved user-facing messages in `firewall.rs`, `discovery.rs`, `app.rs`, `README.md`, and `website/index.html` (SmartScreen tip + uninstall instructions).
- Enabled `TCP_NODELAY` on the RTSP control socket in `src/protocol/raop.rs` and preallocated the line buffer in `src/protocol/rtsp.rs`.
- Removed unused helper methods in `src/audio/encoder.rs`, `src/audio/resampler.rs`, and `src/audio/ring_buffer.rs`.
- Reduced steady-state allocations and CPU work across `RetransmitBuffer::store`, `export_redacted_logs`, `rtsp::send_request`, `rtsp::read_bounded_line`, `RaopSession`, `AudioEncoder::sdp_codec_lines_for`, `converter.rs`, `test_tone.rs`, `hotkey.rs`, `pipeline.rs`, and `generate_app_icon`.
- Improved shutdown responsiveness during WASAPI error retry backoff and reconnect backoff (`wait_or_stop`).
- Extracted `to_wide` UTF-16 helpers in `autostart.rs` and `firewall.rs`.
- Synced all 19 translated READMEs under `docs/` with the 3-step Quick Start and live website downloader link.
- Added `docs/FAQ.md`, `.editorconfig`, `CODE_OF_CONDUCT.md`, GitHub Pages website, and issue/PR templates.

## [1.1.0] - 2026-12-22

### Fixed
- Resolved Windows MSVC compilation and Clippy (`-D warnings`) findings across `resampler.rs`, `discovery.rs`, `rtp.rs`, `wasapi.rs`, `credentials.rs`, `theme.rs`, `raop.rs`, and `app.rs`.
- Replaced unmaintained `chrono` (`RUSTSEC-2026-0543`) with a zero-dependency UTC timestamp formatter in `src/logging.rs`.
- Added `deny.toml`, committed `Cargo.lock`, and upgraded GitHub Actions workflows to Node.js 24-compatible action versions with direct `cargo-audit`, `cargo-deny`, and Gitleaks secret scanning.

## [1.0.0] - 2026-12-22

### Released
- First major release of HomePod for Windows with WASAPI loopback capture, ALAC/PCM encoding, RAOP (AirPlay 1) streaming, mDNS discovery, system tray integration, and Windows 11 UI.

## [0.1.0] - 2026-12-22

### Added
- Native Rust Windows desktop app (`HomePodForWindows.exe`) with Windows 11 Fluent-inspired `eframe`/`egui` UI (dark & light themes) and procedural app/tray icon.
- Real-time WASAPI loopback audio capture (`eRender` + `AUDCLNT_STREAMFLAGS_LOOPBACK`) with automatic recovery on device switch, disconnect, and sleep/wake.
- Lock-free bounded SPSC ring buffer, zero-allocation PCM format conversion & multichannel downmix, and Hermite stereo resampler (`44.1 kHz` / `48 kHz`).
- Real ALAC lossless encoder (`alac-encoder`) + uncompressed `L16` PCM fallback.
- Legitimate pure-Rust RAOP (AirPlay 1) RTSP + RTP/UDP streaming engine with periodic NTP sync packets, retransmit handling, volume control (`SET_PARAMETER`), and clean `TEARDOWN`.
- mDNS discovery (`_raop._tcp.local.` & `_airplay._tcp.local.`) with AirPlay 2 auth detection + manual IP/port connection.
- **Test Audio** chime routed through the live capture -> ring buffer -> encoder -> RAOP transport pipeline.
- *Stream only* mode (mutes local Windows output via `IAudioEndpointVolume` and cleanly restores on disconnect/exit) and *Local + Stream* mode.
- System tray icon, reversible *Start with Windows* registry toggle, conflict-safe global hotkey, Windows Credential Manager helper, and one-click UAC Private-network Firewall setup/cleanup.
- Redacted diagnostic log export, unit tests, simulated mock-receiver integration tests, and GitHub Actions CI + Release workflows.
