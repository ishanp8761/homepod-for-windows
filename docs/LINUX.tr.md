# HomePod for Windows — Linux Rehberi

Deneysel v2 temeli (`x86_64-unknown-linux-gnu`). Tüm komutlar için [docs/LINUX.md](LINUX.md) dosyasına bakın.

- `./installer/linux/install.sh` ile kurun, `build-deb.sh` ile `.deb` ve `build-appimage.sh` ile `AppImage` oluşturun.
- Config: `~/.config/HomePodForWindows/config.toml`
- Debian/Ubuntu üzerinde kaynaktan derlemek için GTK/X11 geliştirme paketleri (`libgtk-3-dev`, `libxdo-dev` vb. — bkz. `docs/LINUX.md`) gerekir. Linux derlemesi `clippy -D warnings` ile uyarısız geçer.
- `build-deb.sh` ve `build-appimage.sh` betikleri `VERSION` değerini sıkı doğrular; yedek ses döngüsü paketleri tam örnekleme hızına (`44.1`/`48 kHz`) göre zamanlar.
