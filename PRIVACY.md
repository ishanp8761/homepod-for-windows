# Privacy Policy

**Effective date:** December 25, 2026

HomePod for Windows is designed to be private by default.

## Data We Collect
**None.** HomePod for Windows does **not** collect, store, transmit, or sell any personal data, usage analytics, telemetry, crash reports, or audio recordings.

## Local Network Only
All audio streaming and device discovery happen exclusively over your local Wi-Fi / LAN (mDNS UDP 5353, RTSP TCP, and RAOP RTP/UDP).

## Diagnostic Logs
If you choose to click **Copy Redacted Logs**, the app automatically strips IPv4/IPv6 addresses, MAC/device IDs, and authentication headers before placing the text on your clipboard. Nothing is sent automatically.

## Checking for Updates
The app does not phone home or check for updates in the background. Clicking **Check for Updates** simply opens the official GitHub Releases page in your web browser.

## Credentials
If optional device credentials are stored, they are saved securely inside Windows Credential Manager — never in plaintext config files.

## Contact
Questions? Open an issue or discussion at https://github.com/ishanp8761/homepod-for-windows.

---

> **v1.5.0+ Note:** Language selection, remembered speakers, protocol preferences, and diagnostics remain strictly local-only with zero telemetry.

## Zero-Telemetry Additions (v1.5.0+)
- The **Test Connection** probe only contacts the exact LAN host and port you enter.
- **VPN/LAN hints** are calculated 100% locally in memory with no network traffic.
- **Copy Support Report** uses the same automatic IPv4/IPv6/MAC/secret redaction pipeline as **Copy Redacted Logs**.
