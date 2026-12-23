# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Fixed
- Added scoped `cargo-deny` license exception for `epaint_default_fonts` (`OFL-1.1` and `LicenseRef-UFL-1.0`) and removed unused license allowances from `deny.toml`.
- Matched removed mDNS services in `src/protocol/discovery.rs` by exact instance name instead of substring to avoid evicting unrelated speakers.
- Zeroed temporary secret heap buffer after `CredWriteW` and enforced Windows Credential Manager's 2560-byte blob limit in `src/platform/credentials.rs`.
- Used `CARGO_PKG_VERSION` for the RTSP `User-Agent` header in `src/protocol/rtsp.rs`.

### Changed
- Reduced steady-state allocations in `RetransmitBuffer::store`, `export_redacted_logs`, `rtsp::send_request`, and `rtsp::read_bounded_line`.
- Streamlined `AudioEncoder::encode_packet`, `StereoResampler::process`, `audio_ring_buffer`, and `AppConfig` path helpers.
- Added Swedish, Vietnamese, Indonesian, and Czech README translations under `docs/`.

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
