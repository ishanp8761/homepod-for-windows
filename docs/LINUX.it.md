# HomePod for Windows — Guida Linux

Base sperimentale v2 (`x86_64-unknown-linux-gnu`). Consulta [docs/LINUX.md](LINUX.md) per i comandi completi.

- Installa localmente con `./installer/linux/install.sh`, pacchetto `.deb` con `build-deb.sh` e `AppImage` con `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- La compilazione da sorgente su Debian/Ubuntu richiede i pacchetti GTK/X11 (`libgtk-3-dev`, `libxdo-dev`, ecc. — vedi `docs/LINUX.md`). La build Linux passa pulita con `clippy -D warnings`.
- `build-deb.sh` e `build-appimage.sh` validano rigorosamente `VERSION` e il loop audio di fallback temporizza i pacchetti alla frequenza esatta (`44.1`/`48 kHz`).
