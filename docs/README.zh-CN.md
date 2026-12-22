# HomePod for Windows

一款轻量、开源、独立的 Windows 桌面应用（`HomePodForWindows.exe`），使用纯 Rust 编写，通过本地 Wi-Fi 将 Windows 系统音频（Spotify、浏览器、游戏、Discord 等）无线串流至 AirPlay/RAOP 扬声器。

- **零云端依赖、零遥测、零广告**
- **零外部运行时**（无需 Electron、Node.js、Python 或 iTunes）
- **单一原生 Windows 可执行文件**，支持 Windows 11 浅色/深色主题与系统托盘集成

> **免责声明：**“Apple”、“HomePod”、“HomePod mini” 和 “AirPlay” 是 Apple Inc. 的商标。本项目为独立开源软件，**与 Apple Inc. 无任何关联。**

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
