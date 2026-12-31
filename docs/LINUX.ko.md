# HomePod for Windows — Linux 가이드

실험적 v2 기반 (`x86_64-unknown-linux-gnu`). 전체 명령은 [docs/LINUX.md](LINUX.md)를 참고하세요.

- `./installer/linux/install.sh`로 설치하고 `build-deb.sh`로 `.deb`, `build-appimage.sh`로 `AppImage`를 빌드할 수 있습니다.
- Config: `~/.config/HomePodForWindows/config.toml`
- Debian/Ubuntu에서 소스 빌드를 하려면 GTK/X11 개발 패키지(`libgtk-3-dev`, `libxdo-dev` 등 — `docs/LINUX.md` 참고)가 필요합니다. Linux 빌드는 `clippy -D warnings`를 경고 없이 통과합니다.
- `build-deb.sh`와 `build-appimage.sh`는 `VERSION`을 엄격히 검증하며, 폴백 오디오 루프는 목표 샘플레이트(`44.1`/`48 kHz`)에 맞춰 정확히 페이싱합니다.
