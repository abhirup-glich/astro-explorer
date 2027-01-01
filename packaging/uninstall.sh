#!/usr/bin/env bash
set -euo pipefail

PREFIX="${HOME}/.local"
rm -f "${PREFIX}/bin/astro-explorer"
rm -f "${PREFIX}/share/applications/astro-explorer.desktop"
rm -f "${PREFIX}/share/icons/hicolor/scalable/apps/astro-explorer.svg"
for sz in 32 48 64 128 256 512; do
  rm -f "${PREFIX}/share/icons/hicolor/${sz}x${sz}/apps/astro-explorer.png"
done

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${PREFIX}/share/applications" >/dev/null 2>&1 || true
fi
echo "Astro Explorer uninstalled from ${PREFIX}."
echo "(User config & saved profiles in ~/.config/astro-explorer were kept.)"
