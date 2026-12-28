# HomePod for Windows

纯 Rust 编写的免费开源 Windows 应用（`HomePodForWindows.exe`），通过 Wi-Fi 将电脑音频无线串流至 AirPlay/RAOP 扬声器。零云端、零遥测、零多余软件。

🌐 **[官方网站与下载](https://ishanp8761.github.io/homepod-for-windows/)**

> **免责声明：**“Apple”、“HomePod” 和 “AirPlay” 是 Apple Inc. 的商标。本项目为独立开源软件。

## 快速开始
1. 从 [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) 下载 `HomePodForWindows.exe`。
2. 在与扬声器相同的 Wi-Fi 下运行。
3. 在 **Speakers** 中选择扬声器并点击 **Connect**。

## 兼容性 (`v1.5.0`)
- **支持：** Shairport Sync、AirPort Express、OwnTone 与 AirPlay 1 (RAOP) 扬声器。
- **受限：** Apple HomePod (OS 14–18+) 可能返回 `403 Forbidden`（双模 AirPlay 2 + 1 自动回退）。
- **功能：** 休眠/唤醒重连、按应用音频路由、硬件音量/媒体键同步。

## 许可证
MIT 许可证 — 详见 [LICENSE](../LICENSE) · [FAQ](FAQ.md)

## 新功能（DSP、同步与自动化）
- **零分配实时 DSP**：5 段双二阶 EQ、左右声道平衡、夜间模式（DRC 限幅器）以及 Mid/Side 立体声展宽。
- **智能语音闪避**：在 Zoom、Teams 或 Discord 通话期间平滑降低音乐音量。
- **自适应 Wi-Fi 抖动缓冲（100–3000 ms）** 以及 PTP 端口常量（UDP 319/320）。
- **自愈式自动重连与智能待机**（静音 30 秒后自动释放）、DACP 解析器以及 CLI 参数（`--connect`, `--daemon`）。
