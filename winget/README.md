# winget Manifests

Ready-to-submit `winget` manifests for `v1.5.0` using the verified SHA256 digest from GitHub Releases:

- `ishanp8761.HomePodForWindows.yaml`
- `ishanp8761.HomePodForWindows.installer.yaml`
- `ishanp8761.HomePodForWindows.locale.en-US.yaml`

Validate locally on Windows with:

```powershell
winget validate --manifest winget
```

Submit updates to `microsoft/winget-pkgs` after verifying the release hash matches `SHA256SUMS.txt` and checking the digest on [VirusTotal](https://www.virustotal.com/gui/home/upload).

## v1.5.0+ Highlights
Includes Silence Fast-Bypass, Sleep Timer (30s fade-out), Safe Max Volume Cap, per-speaker volume recall, live L/R level meter & 0–100 Health Score, soft-knee peak limiter, 1-click Smart Audio Profile chips, async TCP/RTSP speaker probe with VPN/LAN hints, redacted Support Reports, and 60-language docs.
