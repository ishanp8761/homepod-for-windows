# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| `1.5.x` | Yes (actively maintained; dual AirPlay 2 + AirPlay 1 fallback) |
| `1.2.x` | Security fixes only |
| `1.1.x` | EOL |
| `0.1.x` | EOL |

## Security & Privacy Architecture

- **Local-only networking:** HomePod for Windows communicates exclusively on your local LAN/Wi-Fi (mDNS UDP 5353, RTSP TCP, and RAOP RTP/UDP). There are zero cloud servers, telemetry endpoints, analytics, or update trackers.
- **Privacy & Terms:** See [PRIVACY.md](PRIVACY.md) and [TERMS.md](TERMS.md).
- **Credential storage:** Any device credentials or pairing secrets are stored via Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW`), never in plaintext configuration files. Temporary credential buffers are wiped via volatile zeroization (`write_volatile` + compiler fence) after writing and bounded to Windows Credential Manager's 2560-byte limit.
- **Strict audio format & frame validation:** WASAPI `WAVE_FORMAT_EXTENSIBLE` streams explicitly verify `KSDATAFORMAT_SUBTYPE_PCM` / `KSDATAFORMAT_SUBTYPE_IEEE_FLOAT`, cap capture frame scratch allocations against malformed driver bursts, and safely handle pre-initialized COM apartments (`RPC_E_CHANGED_MODE`).
- **No custom cryptography:** No custom cryptographic primitives are implemented.
- **Injection-safe Windows Firewall & Autostart helpers:** UAC firewall setup invokes `netsh.exe` directly via `ShellExecuteW` (never `cmd.exe` or PowerShell string interpolation) and both firewall and HKCU Run helpers strictly reject quotes, control characters, shell/environment expansion characters (`%`, `$`, `` ` ``), and `..` path traversal.
- **Bounded network & protocol parsing:** RTSP headers (rejecting empty keys and control-byte smuggling), line lengths, body lengths (64 KiB cap), HAP TLV8 payloads (64 KiB / 128 items / 16 KiB per value), mDNS discovery table (128-device cap, rejecting `port == 0`), and RTP retransmit/timing responses (strictly filtered to the connected peer IP) are bounded to prevent memory exhaustion and reflection/amplification.
- **Log redaction & anti-forging:** Event messages strip CR/LF control characters and cap line length; exported diagnostic logs automatically redact IPv4/IPv6 addresses, MAC/AirPlay device IDs, and secret/auth/token/cookie headers while keeping UTC timestamps intact.
- **Static website hardening:** Release links are built with safe DOM APIs (zero `innerHTML`), validated against `https:` GitHub hosts, and served with `no-referrer` and `rel="noopener noreferrer"`.

## Reporting a Vulnerability

Please report security vulnerabilities privately via GitHub Security Advisories
on this repository rather than opening a public issue.

---

## VirusTotal & SHA-256 Verification (`v1.5.0`)

Every GitHub Release includes a `SHA256SUMS.txt` file containing the SHA-256 digests of `HomePodForWindows.exe`, `HomePodForWindows-Setup-v1.5.0-x86_64.exe`, and the portable ZIP.

1. Download the `v1.5.0` binary and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
2. Verify the digest locally in PowerShell:
   ```powershell
   Get-FileHash HomePodForWindows-Setup-v1.5.0-x86_64.exe -Algorithm SHA256
   ```
3. Search or upload that file/hash on [VirusTotal](https://www.virustotal.com/gui/home/upload) to independently verify it is clean.

> **Note:** No fabricated VirusTotal scan URL is hardcoded before the `v1.5.0` release binaries are compiled by GitHub Actions. Always verify the exact hash published in `SHA256SUMS.txt` for the release you download.

## Automated Security Checks

CI runs `cargo audit`, `cargo deny check`, `Gitleaks` secret scanning, and `cargo clippy --all-targets -- -D warnings` on Rust 1.80+ toolchains.

## Local Speaker Probe & Support Reports (v1.5.0+)
- **Speaker probe (`src/protocol/probe.rs`):** Only runs when the user clicks **Test Connection**. Enforces host/port validation, bounded timeouts (`100 ms–5 s`), IPv4-first connect, and bounded RTSP response parsing.
- **VPN / LAN subnet classifier (`src/protocol/network.rs`):** Pure offline address classification; performs zero DNS queries or outbound HTTP requests.
- **Redacted support reports (`src/logging.rs`):** **Copy Support Report** automatically strips IPv4, IPv6, MAC/device IDs, and secret tokens before placing markdown on the clipboard.
