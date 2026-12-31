# HomePod for Windows — Руководство для Linux

Экспериментальная основа v2 (`x86_64-unknown-linux-gnu`). Полные команды см. в [docs/LINUX.md](LINUX.md).

- Локальная установка через `./installer/linux/install.sh`, пакет `.deb` через `build-deb.sh`, `AppImage` через `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Для сборки из исходников в Debian/Ubuntu нужны dev-пакеты GTK/X11 (`libgtk-3-dev`, `libxdo-dev` и др. — см. `docs/LINUX.md`). Сборка на Linux проходит чисто с `clippy -D warnings`.
- Скрипты `build-deb.sh` и `build-appimage.sh` строго проверяют `VERSION`, а резервный аудиоцикл точно выдерживает темп по частоте дискретизации (`44.1`/`48 kHz`).
