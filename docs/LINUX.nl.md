# HomePod for Windows — Linux-gids

Experimentele v2-basis (`x86_64-unknown-linux-gnu`). Zie [docs/LINUX.md](LINUX.md) voor alle commando's.

- Installeer lokaal met `./installer/linux/install.sh`, bouw `.deb` met `build-deb.sh` en `AppImage` met `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Bouwen vanaf broncode op Debian/Ubuntu vereist GTK/X11-ontwikkelpakketten (`libgtk-3-dev`, `libxdo-dev`, enz. — zie `docs/LINUX.md`). De Linux-build slaagt schoon met `clippy -D warnings`.
- `build-deb.sh` en `build-appimage.sh` valideren `VERSION` strikt, en de fallback-audiolus timet pakketten exact op de doelsamplefrequentie (`44.1`/`48 kHz`).
