# Getting Started (Windows 10 / 11)

No installer, no accounts, and no extra software required.

## 1. Download
- Open the [website](https://ishanp8761.github.io/homepod-for-windows/) or [GitHub Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
- Click **Download Latest (.exe)** to save `HomePodForWindows.exe` anywhere (for example, your Desktop or Downloads folder).

## 2. Verify Safety (Optional)
- Compare your download against `SHA256SUMS.txt` on the Releases page using PowerShell:
  ```powershell
  Get-FileHash HomePodForWindows.exe -Algorithm SHA256
  ```
- You can also upload or search that hash on [VirusTotal](https://www.virustotal.com/gui/home/upload) to independently confirm the file is clean.

## 3. First Launch
- Double-click `HomePodForWindows.exe`.
- Because this is a free, unsigned open-source app, Windows SmartScreen may show **"Windows protected your PC"**. Click **More info → Run anyway**.

## 4. Connect to Your Speaker
1. Make sure your PC and speaker are on the **same Wi-Fi network**.
2. Open the **Speakers** tab, find your speaker, and click **Connect**.
3. If your speaker does not appear automatically:
   - Open **Windows & Firewall** and click **Setup Firewall Rule (UAC)**, **or**
   - Enter the speaker's IPv4 or IPv6 address under **Manual IP Connection** (port `5000` or `7000`), or launch with `--connect <HOST[:PORT]>` (for IPv6 with port: `--connect [::1]:5000`; run `--help` for all CLI flags).
   - Enable **Auto-connect to last speaker on launch** under **Windows & Firewall** to reconnect automatically on startup.

## 5. Adjust Audio (Optional)
- **Stream only** mutes your PC speakers while streaming and restores them when you disconnect.
- **Audio & Latency**: pick **Gaming (150 ms)** for low delay, **Music (1000 ms)** for the smoothest playback, or a custom buffer (`100–3000 ms`).
- **Advanced DSP**: EQ, balance, Night Mode DRC, stereo widening, and voice ducking stay active across reconnects and speaker switches (clicking **Reset Audio Defaults** resets both audio and DSP controls).
- **Global Mute Hotkey**: press `Ctrl+Shift+H` (or `Ctrl+Alt+H`) anytime.

## 6. How to Uninstall
HomePod for Windows is completely portable:
1. *(Optional)* Turn off **Start with Windows** and click **Remove Firewall Rule (Uninstall Cleanup)** in the **Windows & Firewall** tab.
2. Delete `HomePodForWindows.exe`.

---

## Multi-Language Installer (v1.5.0+)

Download `HomePodForWindows-Setup-v1.5.0-x86_64.exe` to choose English, Spanish, French, German, Russian, Hindi, Simplified Chinese, or Japanese during setup. Your choice carries into the app via `--lang`.

---

## Linux Users

See [docs/LINUX.md](LINUX.md) for Linux build and packaging instructions.

## Smart Controls & Quick Diagnostics
1. Use **Test Connection** next to Manual IP to confirm reachability and RTT latency before connecting.
2. Watch the live **L/R level bars**, **CLIP** indicator, and **Health /100** badge in **Speakers** to verify audio is actively flowing.
3. Try the 1-click **Quick Profiles** (`Flat / Studio`, `Bass Boost`, `Low Latency + Voice Clarity`, `Movie Night`) inside **Advanced DSP & Smart Audio**.
4. Set a **Sleep Timer** (`15m`, `30m`, `60m`) or **Safe Max Volume Cap** for comfortable bedtime listening.
5. Need help? Open **Diagnostics** and click **Copy Support Report** to share a privacy-redacted summary.
