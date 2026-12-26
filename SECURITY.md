# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| `1.1.x` | Yes (actively maintained; v2 coming soon) |
| `0.1.x` | EOL |

## Security & Privacy Architecture

- **Local-only networking:** HomePod for Windows communicates exclusively on your local LAN/Wi-Fi (mDNS UDP 5353, RTSP TCP, and RAOP RTP/UDP). There are zero cloud servers, telemetry endpoints, analytics, or update trackers.
- **Privacy & Terms:** See [PRIVACY.md](PRIVACY.md) and [TERMS.md](TERMS.md).
- **Credential storage:** Any device credentials or pairing secrets are stored via Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW`), never in plaintext configuration files. Temporary credential buffers are zeroed after writing and bounded to Windows Credential Manager's 2560-byte limit.
- **Strict audio format validation:** WASAPI `WAVE_FORMAT_EXTENSIBLE` streams explicitly verify `KSDATAFORMAT_SUBTYPE_PCM` / `KSDATAFORMAT_SUBTYPE_IEEE_FLOAT` before decoding so non-PCM bitstreams are safely rejected.
- **No custom cryptography:** No custom cryptographic primitives are implemented.
- **Injection-safe Windows Firewall helper:** UAC firewall setup invokes `netsh.exe` directly via `ShellExecuteW` (never `cmd.exe` or PowerShell string interpolation) with a strictly validated executable path, scoped only to inbound UDP on the `Private` network profile.
- **Bounded network parsing:** RTSP headers, line lengths, body lengths (64 KiB cap), and RTP retransmit counts (64-packet cap) are strictly bounded to prevent memory exhaustion, amplification, or panics on malformed LAN packets.
- **Log redaction:** Exported diagnostic logs automatically redact IPv4 addresses, IPv6 addresses, MAC/AirPlay device IDs, and authentication headers.

## Reporting a Vulnerability

Please report security vulnerabilities privately via GitHub Security Advisories
on this repository rather than opening a public issue.

---

## Automated Security Checks

CI runs `cargo audit`, `cargo deny check`, `Gitleaks` secret scanning, and `cargo clippy --all-targets -- -D warnings` on Rust 1.80+ toolchains.
