# HomePod for Windows — Guía de Linux

Base experimental v2 (`x86_64-unknown-linux-gnu`). Consulta [docs/LINUX.md](LINUX.md) para ver los comandos completos.

- Instala localmente con `./installer/linux/install.sh`, genera `.deb` con `build-deb.sh` y `AppImage` con `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Compilar desde el código fuente en Debian/Ubuntu requiere cabeceras GTK/X11 (`libgtk-3-dev`, `libxdo-dev`, etc.; consulta `docs/LINUX.md`). La compilación en Linux pasa limpia con `clippy -D warnings`.
- `build-deb.sh` y `build-appimage.sh` validan estrictamente `VERSION`, y el bucle de audio alternativo sincroniza paquetes según la frecuencia exacta (`44.1`/`48 kHz`).
