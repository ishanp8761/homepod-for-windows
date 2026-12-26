# Third-Party Notices

HomePod for Windows is distributed under the MIT License and uses the following
open-source Rust crates (all MIT, Apache-2.0, or dual-licensed permissive):

| Crate | Purpose | License |
| --- | --- | --- |
| `eframe` / `egui` | Native Rust GUI framework | MIT OR Apache-2.0 |
| `epaint_default_fonts` | Embedded default UI fonts (via `egui`) | (MIT OR Apache-2.0) AND OFL-1.1 AND LicenseRef-UFL-1.0 |
| `alac-encoder` | Rust port of Apple's open-source ALAC encoder | Apache-2.0 |
| `mdns-sd` | Multicast DNS (`_raop._tcp`, `_airplay._tcp`) discovery | MIT OR Apache-2.0 |
| `windows` | Official Microsoft Windows API bindings (WASAPI, CredMan, Registry, Shell) | MIT OR Apache-2.0 |
| `tray-icon` | Native Windows system tray icon and menu | MIT OR Apache-2.0 |
| `global-hotkey` | Conflict-safe global keyboard shortcuts | MIT OR Apache-2.0 |
| `serde` / `toml` | Configuration serialization | MIT OR Apache-2.0 |
| `directories` | Standard Windows AppData config paths | MIT OR Apache-2.0 |
| `thiserror` / `tracing` / `tracing-subscriber` | Structured errors and local diagnostics | MIT |
| `regex` / `rand` | Log redaction and session/SSRC RNG | MIT OR Apache-2.0 |
| `winresource` | Windows version metadata embedding | MIT |

No GPL-licensed libraries (such as `airplay2-rs` or `owntone-server`) are linked
into this MIT-licensed binary.

---

## Installer Tooling

- **Inno Setup 6** (build-time packaging only; not linked into `HomePodForWindows.exe`).
