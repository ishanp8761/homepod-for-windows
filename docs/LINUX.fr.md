# HomePod for Windows — Guide Linux

Base expérimentale v2 (`x86_64-unknown-linux-gnu`). Consultez [docs/LINUX.md](LINUX.md) pour les commandes complètes.

- Installation locale via `./installer/linux/install.sh`, paquet `.deb` via `build-deb.sh` et `AppImage` via `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- La compilation depuis les sources sous Debian/Ubuntu nécessite les paquets GTK/X11 (`libgtk-3-dev`, `libxdo-dev`, etc. — voir `docs/LINUX.md`). La compilation Linux passe sans avertissement (`clippy -D warnings`).
- `build-deb.sh` et `build-appimage.sh` valident strictement `VERSION`, et la boucle audio de secours cadence les paquets à la fréquence cible exacte (`44.1`/`48 kHz`).
