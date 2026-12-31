# HomePod for Windows — Průvodce pro Linux

Experimentální základ v2 (`x86_64-unknown-linux-gnu`). Plné příkazy najdete v [docs/LINUX.md](LINUX.md).

- Instalace přes `./installer/linux/install.sh`, balíček `.deb` přes `build-deb.sh`, `AppImage` přes `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Kompilace ze zdrojového kódu na Debian/Ubuntu vyžaduje vývojové balíčky GTK/X11 (`libgtk-3-dev`, `libxdo-dev` atd. — viz `docs/LINUX.md`). Sestavení na Linuxu prochází bez varování (`clippy -D warnings`).
- Skripty `build-deb.sh` a `build-appimage.sh` striktně ověřují `VERSION` a záložní smyčka časuje pakety přesně podle vzorkovací frekvence (`44.1`/`48 kHz`).
