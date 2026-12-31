# HomePod for Windows — Linux-Handbuch

Experimentelle v2-Grundlage (`x86_64-unknown-linux-gnu`). Vollständige Befehle unter [docs/LINUX.md](LINUX.md).

- Lokal installieren mit `./installer/linux/install.sh`, `.deb` mit `build-deb.sh`, `AppImage` mit `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Für den Build aus dem Quellcode unter Debian/Ubuntu werden GTK-/X11-Entwicklungspakete benötigt (`libgtk-3-dev`, `libxdo-dev` usw. — siehe `docs/LINUX.md`). Der Linux-Build läuft sauber mit `clippy -D warnings`.
- `build-deb.sh` und `build-appimage.sh` validieren `VERSION` streng, und die Fallback-Audioschleife taktet exakt nach Ziel-Abtastrate (`44.1`/`48 kHz`).
