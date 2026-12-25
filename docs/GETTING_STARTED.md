# Getting Started (Windows 10 / 11)

No installer, no accounts, and no extra software required.

## 1. Download
- Open the [website](https://ishanp8761.github.io/homepod-for-windows/) or [GitHub Releases](https://github.com/ishanp8761/homepod-for-windows/releases).
- Click **Download Latest (.exe)** to save `HomePodForWindows.exe` anywhere (for example, your Desktop or Downloads folder).

## 2. First Launch
- Double-click `HomePodForWindows.exe`.
- Because this is a free, unsigned open-source app, Windows SmartScreen may show **"Windows protected your PC"**. Click **More info → Run anyway** (you can always verify the download with `SHA256SUMS.txt` first).

## 3. Connect to Your Speaker
1. Make sure your PC and speaker are on the **same Wi-Fi network**.
2. Open the **Speakers** tab, find your speaker, and click **Connect**.
3. If your speaker does not appear automatically:
   - Open **Windows & Firewall** and click **Setup Firewall Rule (UAC)**, **or**
   - Enter the speaker's IP address under **Manual IP Connection** (port `5000` or `7000`).

## 4. Adjust Audio (Optional)
- **Stream only** mutes your PC speakers while streaming and restores them when you disconnect.
- **Audio & Latency**: pick **Gaming (150 ms)** for low delay or **Music (1000 ms)** for the smoothest playback.
- **Global Mute Hotkey**: press `Ctrl+Shift+H` (or `Ctrl+Alt+H`) anytime.

## 5. How to Uninstall
HomePod for Windows is completely portable:
1. *(Optional)* Turn off **Start with Windows** and click **Remove Firewall Rule (Uninstall Cleanup)** in the **Windows & Firewall** tab.
2. Delete `HomePodForWindows.exe`.
