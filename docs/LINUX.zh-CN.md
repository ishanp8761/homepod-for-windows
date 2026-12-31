# HomePod for Windows — Linux 指南

实验性 v2 基础模块 (`x86_64-unknown-linux-gnu`)。完整命令请参阅 [docs/LINUX.md](LINUX.md)。

- 使用 `./installer/linux/install.sh` 本地安装，`build-deb.sh` 构建 `.deb`，`build-appimage.sh` 构建 `AppImage`。
- Config: `~/.config/HomePodForWindows/config.toml`
- 在 Debian/Ubuntu 上从源码构建需要安装 GTK/X11 开发包（`libgtk-3-dev`、`libxdo-dev` 等，详见 `docs/LINUX.md`）。Linux 构建现已通过 `clippy -D warnings` 无警告检查。
- `build-deb.sh` 与 `build-appimage.sh` 会严格校验 `VERSION`，非 Windows 音频回退循环按目标采样率（`44.1`/`48 kHz`）精确节拍以防欠载。
