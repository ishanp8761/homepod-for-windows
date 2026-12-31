#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-1.5.0}"
if [[ ! "${VERSION}" =~ ^[0-9A-Za-z._~+-]+$ || "${VERSION}" == *".."* ]]; then
  echo "Invalid VERSION '${VERSION}'. Allowed characters: 0-9 A-Z a-z . _ ~ + -" >&2
  exit 1
fi
BIN_SRC="${2:-target/x86_64-unknown-linux-gnu/release/HomePodForWindows}"
STAGE="dist/deb/homepod-for-windows_${VERSION}_amd64"

if [[ ! -f "${BIN_SRC}" ]]; then
  echo "Binary not found at ${BIN_SRC}" >&2
  exit 1
fi

rm -rf "${STAGE}"
mkdir -p "${STAGE}/DEBIAN" "${STAGE}/usr/local/bin" "${STAGE}/usr/share/applications"

cat > "${STAGE}/DEBIAN/control" <<EOF
Package: homepod-for-windows
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: amd64
Maintainer: HomePod for Windows Contributors
Description: Lightweight AirPlay/RAOP audio streamer over local Wi-Fi
EOF

install -m 755 "${BIN_SRC}" "${STAGE}/usr/local/bin/HomePodForWindows"
install -m 644 "$(dirname "$0")/homepod-for-windows.desktop" "${STAGE}/usr/share/applications/homepod-for-windows.desktop"

dpkg-deb --build "${STAGE}"
echo "Built ${STAGE}.deb"
