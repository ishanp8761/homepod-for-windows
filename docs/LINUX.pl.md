# HomePod for Windows — Przewodnik dla Linuxa

Eksperymentalna baza v2 (`x86_64-unknown-linux-gnu`). Pełne polecenia znajdują się w [docs/LINUX.md](LINUX.md).

- Instalacja przez `./installer/linux/install.sh`, pakiet `.deb` przez `build-deb.sh`, `AppImage` przez `build-appimage.sh`.
- Config: `~/.config/HomePodForWindows/config.toml`
- Kompilacja ze źródeł na Debian/Ubuntu wymaga pakietów deweloperskich GTK/X11 (`libgtk-3-dev`, `libxdo-dev` itd. — zob. `docs/LINUX.md`). Build na Linuksie przechodzi bez ostrzeżeń (`clippy -D warnings`).
- Skrypty `build-deb.sh` i `build-appimage.sh` ściśle walidują `VERSION`, a zapasowa pętla audio synchronizuje pakiety dokładnie z częstotliwością próbkowania (`44.1`/`48 kHz`).
