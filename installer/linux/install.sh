#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
BIN_SRC="${1:-target/x86_64-unknown-linux-gnu/release/HomePodForWindows}"
DESKTOP_SRC="${SCRIPT_DIR}/homepod-for-windows.desktop"
PREFIX="${HOME}/.local"
BIN_DIR="${PREFIX}/bin"
APP_DIR="${PREFIX}/share/applications"

if [[ ! -f "${BIN_SRC}" ]]; then
  echo "Binary not found at ${BIN_SRC}. Build first with:" >&2
  echo "  cargo build --release --target x86_64-unknown-linux-gnu" >&2
  exit 1
fi

if [[ ! -f "${DESKTOP_SRC}" ]]; then
  echo "Desktop entry not found at ${DESKTOP_SRC}" >&2
  exit 1
fi

mkdir -p "${BIN_DIR}" "${APP_DIR}"
install -m 755 "${BIN_SRC}" "${BIN_DIR}/HomePodForWindows"
install -m 644 "${DESKTOP_SRC}" "${APP_DIR}/homepod-for-windows.desktop"

echo "Installed HomePodForWindows to ${BIN_DIR}/HomePodForWindows"
echo "Desktop entry installed to ${APP_DIR}/homepod-for-windows.desktop"
