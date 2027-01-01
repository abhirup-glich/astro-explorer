#!/usr/bin/env bash
set -euo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PREFIX="${HOME}/.local"
BIN_DIR="${PREFIX}/bin"
APP_MENU_DIR="${PREFIX}/share/applications"
ICON_BASE="${PREFIX}/share/icons/hicolor"

mkdir -p "${BIN_DIR}" "${APP_MENU_DIR}" "${ICON_BASE}/scalable/apps"

install -m 755 "${APP_DIR}/astro-explorer" "${BIN_DIR}/astro-explorer"

for sz in 32 48 64 128 256 512; do
  mkdir -p "${ICON_BASE}/${sz}x${sz}/apps"
  install -m 644 "${APP_DIR}/icons/icon_${sz}.png" "${ICON_BASE}/${sz}x${sz}/apps/astro-explorer.png"
done
install -m 644 "${APP_DIR}/icons/astro-explorer.svg" "${ICON_BASE}/scalable/apps/astro-explorer.svg"

sed "s|^Exec=.*|Exec=${BIN_DIR}/astro-explorer|" "${APP_DIR}/astro-explorer.desktop" > "${APP_MENU_DIR}/astro-explorer.desktop"
chmod 644 "${APP_MENU_DIR}/astro-explorer.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${APP_MENU_DIR}" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f "${ICON_BASE}" >/dev/null 2>&1 || true
fi

echo "Astro Explorer installed to ${BIN_DIR}/astro-explorer"
echo "Desktop launcher created at ${APP_MENU_DIR}/astro-explorer.desktop"
echo "If '${BIN_DIR}' is not on your PATH, launch Astro Explorer from your app menu."
