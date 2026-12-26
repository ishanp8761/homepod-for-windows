#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-1.2.0}"
BIN_SRC="${2:-target/x86_64-unknown-linux-gnu/release/HomePodForWindows}"
APPDIR="dist/HomePodForWindows.AppDir"

if [[ ! -f "${BIN_SRC}" ]]; then
  echo "Binary not found at ${BIN_SRC}"
  exit 1
fi

rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin" "${APPDIR}/usr/share/applications"

install -m 755 "${BIN_SRC}" "${APPDIR}/usr/bin/HomePodForWindows"
install -m 644 "$(dirname "$0")/homepod-for-windows.desktop" "${APPDIR}/homepod-for-windows.desktop"
ln -sf usr/bin/HomePodForWindows "${APPDIR}/AppRun"

if command -v appimagetool >/dev/null 2>&1; then
  appimagetool "${APPDIR}" "dist/HomePodForWindows-${VERSION}-x86_64.AppImage"
else
  echo "appimagetool not found; prepared AppDir at ${APPDIR}"
fi
