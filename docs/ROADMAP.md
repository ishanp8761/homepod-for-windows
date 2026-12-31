# Technical Audit & Honest Roadmap

## 1. Zero-Config Setup
- **Already implemented:** Native Windows **WASAPI Loopback** (`AUDCLNT_STREAMFLAGS_LOOPBACK`) — no third-party virtual audio cables and no WSL2 required.
- **Automated firewall rule:** `installer/HomePodForWindows.iss` now registers the scoped Private-profile inbound UDP rule via `netsh.exe` when installed with admin privileges and removes it automatically on uninstall (`src/platform/firewall.rs` also provides `build_remove_mdns_rule_args()`).

## 2. True Stereo Pair & Low-Latency Sync
- **Implemented:** `StereoChannelRole` and `apply_channel_role` (`src/audio/converter.rs`) plus `StereoPairRoute` (`src/protocol/stereo.rs`) for L/R dual-mono channel routing.
- **Reliability, performance & security (v1.5.0):**
  - **Protocol & sync:** RTP timing request/response responder (`0x52`/`0x53`), live `retransmits` & adaptive `jitter_ms` metrics, dual-stack IPv4-first connect fallback, IPv6 `--connect` & RAOP URIs, strict `RTSP/1.0`/`1.1` & CSeq validation, and dotted mDNS names.
  - **Low-latency audio:** contiguous `memcpy` ring buffer, reusable `RetransmitBuffer` slots across `FLUSH`, coalesced `SetVolume` commands, startup backlog flush, denormal-free `NaN`-safe DSP/DRC/widener/resampler, zero-overhead PCM mode, and 4.0/7.1 surround downmix.
  - **Hardening:** Windows COM `RPC_E_CHANGED_MODE` safety, capped WASAPI frame scratch, volatile credential zeroization, bounded HAP TLV8 & mDNS tables, hardened firewall/autostart/Linux packaging scripts, anti-forging redacted logs, and XSS-safe `no-referrer` website.
- **Current limitation (honest):** Native Apple HomePod stereo-pair grouping and AirPlay 2 **PTP (IEEE 1588)** clock synchronization rely on proprietary HAP/FairPlay pairing. This MIT-licensed build currently uses **NTP sync (RAOP / AirPlay 1)** with configurable latency (`100–3000 ms`).

## 3. Native Windows 11 Audio Device Integration (`IMMDevice`)
- **Current limitation (honest):** Standard user-mode Rust apps cannot create native Windows 11 `IMMDevice` playback endpoints via Core Audio alone. That requires a signed **WDM/AVStream virtual audio driver** (Windows Driver Kit + EV code signing).
- **Prepared:** `VirtualEndpointSpec` (`src/platform/endpoint.rs`) defines the metadata interface for a future signed driver.

## Recently Completed (v1.5.0+ Competitor-Gap Upgrade)
- [x] Silence Fast-Bypass with 0 ms wake latency
- [x] Sleep Timer (`15m` / `30m` / `60m`) with smooth 30s cosine fade-out
- [x] Safe Max Volume Cap & per-speaker preferred volume recall
- [x] Live lock-free stereo L/R level meter, `CLIP` indicator & 0–100 Stream Health Score
- [x] Soft-knee peak limiter & 1-click Smart Audio Profile chips in UI
- [x] Non-blocking TCP/RTSP `OPTIONS` speaker reachability probe & offline VPN/LAN hints
- [x] One-click redacted markdown Support Report export
- [x] 60-language documentation parity across all 13 doc suites
