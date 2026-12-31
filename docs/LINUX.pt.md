# HomePod for Windows — Guia Linux

Base experimental v2 (`x86_64-unknown-linux-gnu`). Veja [docs/LINUX.md](LINUX.md) para os comandos completos.

- Instale com `./installer/linux/install.sh`, gere `.deb` com `build-deb.sh` e `AppImage` com `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Compilar do código-fonte no Debian/Ubuntu requer pacotes GTK/X11 (`libgtk-3-dev`, `libxdo-dev`, etc. — veja `docs/LINUX.md`). O build no Linux passa limpo com `clippy -D warnings`.
- `build-deb.sh` e `build-appimage.sh` validam estritamente `VERSION`, e o loop de áudio alternativo cadencia pacotes na taxa exata (`44.1`/`48 kHz`).
