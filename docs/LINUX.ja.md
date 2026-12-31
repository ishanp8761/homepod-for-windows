# HomePod for Windows — Linux ガイド

実験的 v2 基盤 (`x86_64-unknown-linux-gnu`)。完全な手順は [docs/LINUX.md](LINUX.md) を参照してください。

- `./installer/linux/install.sh` でローカル導入、`build-deb.sh` で `.deb`、`build-appimage.sh` で `AppImage` を作成できます。
- Config: `~/.config/HomePodForWindows/config.toml`
- Debian/Ubuntu でソースからビルドするには GTK/X11 開発パッケージ（`libgtk-3-dev`, `libxdo-dev` など — `docs/LINUX.md` を参照）が必要です。Linux ビルドは `clippy -D warnings` で警告なしです。
- `build-deb.sh` / `build-appimage.sh` は `VERSION` を厳密検証し、フォールバック音声ループは目標サンプルレート（`44.1`/`48 kHz`）で正確にペーシングします。
