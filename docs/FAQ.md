# FAQ & Troubleshooting

## My speaker doesn't show up in the list
- Make sure your Windows PC and speaker are on the **same Wi-Fi network** (not a guest/isolated network).
- Open the **Windows & Firewall** tab and click **Setup Firewall Rule (UAC)** to allow private-network UDP traffic.
- You can always connect directly using the speaker's IPv4 or IPv6 address and port (`5000` or `7000`) under **Manual IP Connection** (or via `--connect [fe80::1]:5000`).

## I see a `403 Forbidden` or auth error on my HomePod
Modern HomePod / HomePod mini firmware (HomePod OS 14–18+) typically requires **AirPlay 2** HomeKit (HAP) pairing and rejects unauthenticated AirPlay 1 (RAOP) connections. This app implements legitimate MIT-licensed AirPlay 1 / RAOP (Shairport Sync, AirPort Express, OwnTone, and compatible speakers work directly).

## Audio feels delayed or stutters
Open **Audio & Latency**:
- Pick **Gaming (150 ms)** for lower delay or **Music (1000 ms)** for the smoothest playback over busy Wi-Fi (manual range: `100–3000 ms`), or leave **Auto Adaptive Wi-Fi Jitter Buffer** enabled.
- Toggle between **ALAC** (recommended) and **Uncompressed PCM (L16)** if a receiver prefers raw PCM (PCM mode skips ALAC encoder overhead).
- Active DSP settings (EQ, balance, Night Mode DRC, stereo widening, voice ducking) are preserved across reconnects and speaker switches, and rapid volume/latency slider drags are coalesced without stuttering audio or spamming disk writes.

## My PC speakers are muted after streaming
In **Stream only** mode, local speakers are muted automatically while streaming and restored on disconnect or exit. If the app was force-closed, simply unmute your Windows playback device from the taskbar volume icon.

## How do I auto-connect when launching?
Enable **Auto-connect to last speaker on launch** in **Windows & Firewall**, or launch from CLI/shortcut with `--connect <HOST[:PORT]>` (and optional `--daemon` or `--minimized`). Run `HomePodForWindows --help` for all flags.

## How do I check for updates?
Open **Diagnostics & Logs → Updates** and click **Check for Updates**. No background checks or telemetry are ever sent. *(This project is actively maintained — v2 is coming soon!)*

## Privacy, Terms & Bug Reports
- [Privacy Policy](../PRIVACY.md) · [Terms of Use](../TERMS.md)
- To report a bug, open **Diagnostics & Logs → Copy Redacted Logs** (IPv4/IPv6 addresses, MAC/device IDs, and auth/token/secret/cookie headers are automatically stripped while UTC timestamps remain intact).

---

### Is this project still maintained?

Yes — HomePod for Windows is actively maintained and updated throughout 2027 with bug fixes, latency tuning, dependency updates, and security audits.

---

### Does it run on Linux?

An experimental Linux packaging and platform foundation (`x86_64-unknown-linux-gnu`) is documented in [docs/LINUX.md](LINUX.md).

## New v1.5.0+ Features FAQ
- **How does Silence Fast-Bypass work?** When audio stays below `-72 dBFS` for ~200 ms, DSP filters enter sleep mode (`DSP Idle`) to save CPU and wake instantly on the first audible sample.
- **What happens when the Sleep Timer finishes?** Audio smoothly fades down over the final 30 seconds and the stream disconnects cleanly.
- **How do I prevent accidental loud bursts?** Lower **Safe Max Volume Cap** in **Audio & Latency** (`10%–100%`). All sliders, +/- buttons, and saved speaker volumes respect the ceiling.
- **Why does Test Connection say RTSP 403?** Your speaker is reachable on the network, but its firmware requires AirPlay 2 / HomeKit authentication. In the Apple Home app, try setting **Allow Speaker & TV Access** to **Everyone**.
- **What does Copy Support Report include?** App version, OS/arch, codec, sample rate, latency, 0–100 health score, jitter, retransmits, and the last 40 redacted events (no IPs, MACs, or secrets).
