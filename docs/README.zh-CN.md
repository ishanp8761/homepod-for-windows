# HomePod for Windows

一款轻量、开源、独立的 Windows 桌面应用（`HomePodForWindows.exe`），使用纯 Rust 编写，通过本地 Wi-Fi 将 Windows 系统音频（Spotify、浏览器、游戏、Discord 等）无线串流至 AirPlay/RAOP 扬声器。

🌐 **[官方网站与下载](https://ishanp8761.github.io/homepod-for-windows/)**

- **零云端依赖、零遥测、零广告**
- **零外部运行时**（无需 Electron、Node.js、Python 或 iTunes）
- **单一原生 Windows 可执行文件**，支持 Windows 11 浅色/深色主题与系统托盘集成

> **免责声明：**“Apple”、“HomePod”、“HomePod mini” 和 “AirPlay” 是 Apple Inc. 的商标。本项目为独立开源软件，**与 Apple Inc. 无任何关联。**

---

## 快速开始（3 步）

1. 从 [官方网站](https://ishanp8761.github.io/homepod-for-windows/) 或 [Releases](https://github.com/ishanp8761/homepod-for-windows/releases) 下载 **`HomePodForWindows.exe`**。
2. 确保电脑与扬声器处于同一 Wi-Fi 网络，双击运行即可。
3. 在 **Speakers** 标签页中选择扬声器，点击 **Connect**。

遇到问题？请查看 [FAQ](FAQ.md)。

---

## 协议兼容性 (AirPlay / RAOP)

Apple **AirPlay 2** 使用专有的 HomeKit 配件协议 (HAP) 配对/加密及 FairPlay 认证。**`v1.1.0` 使用纯 Rust 实现标准 AirPlay 1 / RAOP（RTSP + RTP/UDP + ALAC/PCM）发送端。**

| 设备 | 协议 | v1.1.0 状态 | 说明 |
| --- | --- | --- | --- |
| **Shairport Sync** | RAOP (AirPlay 1) | 支持 | 支持 mDNS 发现或手动输入 IP（`5000`/`7000`）。 |
| **AirPort Express** / AirPlay 1 扬声器 | RAOP (AirPlay 1) | 支持 | 支持 ALAC 或 PCM L16。 |
| **OwnTone / AirPlay 1 接收端** | RAOP (AirPlay 1) | 支持 | 标准 RTSP/RTP/ALAC 握手。 |
| **Apple HomePod / HomePod mini** (HomePod OS 14–18+) | AirPlay 2 (HAP / FairPlay) | **受限** | 新版固件可能以 `403 Forbidden` 拒绝 RAOP。 |
| **HomePod 立体声组合 / 多房间** | AirPlay 2 (PTP + HAP) | v1.1.0 不支持 | 需要 PTP 时钟同步与 HAP 加密。 |

---

## 从源码构建

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

构建产物位于 `target\x86_64-pc-windows-msvc\release\HomePodForWindows.exe`。

## 许可证

MIT 许可证 — 详见 [LICENSE](../LICENSE) 与 [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)。

---

> **v1.5.0+（2027 年全年持续更新）：** 现已包含支持自动回退的双模 AirPlay 2 + AirPlay 1 (RAOP) 架构、休眠/唤醒自动重连、按应用音频路由、硬件音量/媒体键同步，以及 8 语言 Windows 安装程序（EN、ES、FR、DE、RU、HI、ZH-CN、JA）。
