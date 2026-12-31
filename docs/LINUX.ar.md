# HomePod for Windows — دليل Linux

حالة تجريبية v2 (`x86_64-unknown-linux-gnu`). راجع [docs/LINUX.md](LINUX.md) للأوامر الكاملة.

- التثبيت المحلي عبر `./installer/linux/install.sh`، وحزمة `.deb` عبر `build-deb.sh`، و`AppImage` عبر `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- تتطلب الترجمة من المصدر حزم التطوير الرسومية لنظام Debian/Ubuntu (`libgtk-3-dev`, `libxdo-dev`, إلخ — انظر `docs/LINUX.md`). البناء على Linux نظيف مع `clippy -D warnings`.
