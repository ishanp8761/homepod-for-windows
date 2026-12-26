#!/usr/bin/env bash
set -euo pipefail

BIN_SRC="${1:-target/x86_64-unknown-linux-gnu/release/HomePodForWindows}"
PREFIX="${HOME}/.local"
BIN_DIR="${PREFIX}/bin"
APP_DIR="${PREFIX}/share/applications"

if [[ ! -f "${BIN_SRC}" ]]; then
  echo "Binary not found at ${BIN_SRC}. Build first with:"
  echo "  cargo build --release --target x86_64-unknown-linux-gnu"
  exit 1
fi

mkdir -p "${BIN_DIR}" "${APP_DIR}"
install -m 755 "${BIN_SRC}" "${BIN_DIR}/HomePodForWindows"
install -m 644 "$(dirname "$0")/homepod-for-windows.desktop" "${APP_DIR}/homepod-for-windows.desktop"

echo "Installed HomePodForWindows to ${BIN_DIR}/HomePodForWindows"
echo "Desktop entry installed to ${APP_DIR}/homepod-for-windows.desktop"
