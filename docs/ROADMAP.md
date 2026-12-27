# Technical Audit & Honest Roadmap

## 1. Zero-Config Setup
- **Already implemented:** Native Windows **WASAPI Loopback** (`AUDCLNT_STREAMFLAGS_LOOPBACK`) — no third-party virtual audio cables and no WSL2 required.
- **Automated firewall rule:** `installer/HomePodForWindows.iss` now registers the scoped Private-profile inbound UDP rule via `netsh.exe` when installed with admin privileges and removes it automatically on uninstall.

## 2. True Stereo Pair & Low-Latency Sync
- **Implemented:** `StereoChannelRole` and `apply_channel_role` (`src/audio/converter.rs`) plus `StereoPairRoute` (`src/protocol/stereo.rs`) for L/R dual-mono channel routing.
- **Current limitation (honest):** Native Apple HomePod stereo-pair grouping and AirPlay 2 **PTP (IEEE 1588)** clock synchronization rely on proprietary HAP/FairPlay pairing. This MIT-licensed build currently uses **NTP sync (RAOP / AirPlay 1)** with configurable latency (`100–2000 ms`).

## 3. Native Windows 11 Audio Device Integration (`IMMDevice`)
- **Current limitation (honest):** Standard user-mode Rust apps cannot create native Windows 11 `IMMDevice` playback endpoints via Core Audio alone. That requires a signed **WDM/AVStream virtual audio driver** (Windows Driver Kit + EV code signing).
- **Prepared:** `VirtualEndpointSpec` (`src/platform/endpoint.rs`) defines the metadata interface for a future signed driver.
