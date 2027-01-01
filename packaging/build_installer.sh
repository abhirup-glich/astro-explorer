#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="5.0.0"
PKG_NAME="astro-explorer"
BIN="${ROOT}/target/release/horoexplorer-rs"
DIST="${ROOT}/dist"
STAGE_DEB="${ROOT}/target/pkg_deb"
STAGE_TAR="${ROOT}/target/pkg_tar/${PKG_NAME}-${VERSION}-linux-x86_64"

if [[ ! -x "${BIN}" ]]; then
  echo "Release binary missing; run: cargo build --release" >&2
  exit 1
fi

rm -rf "${DIST}" "${STAGE_DEB}" "${ROOT}/target/pkg_tar"
mkdir -p "${DIST}"

# ── 1. Debian / Ubuntu (.deb) Package ──
mkdir -p "${STAGE_DEB}/DEBIAN"
mkdir -p "${STAGE_DEB}/usr/bin"
mkdir -p "${STAGE_DEB}/usr/share/applications"
mkdir -p "${STAGE_DEB}/usr/share/icons/hicolor/scalable/apps"
mkdir -p "${STAGE_DEB}/usr/share/doc/${PKG_NAME}"

install -m 755 "${BIN}" "${STAGE_DEB}/usr/bin/${PKG_NAME}"
install -m 644 "${ROOT}/packaging/${PKG_NAME}.desktop" "${STAGE_DEB}/usr/share/applications/${PKG_NAME}.desktop"
install -m 644 "${ROOT}/assets/${PKG_NAME}.svg" "${STAGE_DEB}/usr/share/icons/hicolor/scalable/apps/${PKG_NAME}.svg"

for sz in 32 48 64 128 256 512; do
  mkdir -p "${STAGE_DEB}/usr/share/icons/hicolor/${sz}x${sz}/apps"
  install -m 644 "${ROOT}/assets/icon_${sz}.png" "${STAGE_DEB}/usr/share/icons/hicolor/${sz}x${sz}/apps/${PKG_NAME}.png"
done

cat > "${STAGE_DEB}/usr/share/doc/${PKG_NAME}/README.md" <<'EOF'
# Astro Explorer 5.0.0

100% offline Vedic Astrology suite for Linux (Rust / egui).
- Supports English, Hindi (हिन्दी), and Bengali (বাংলা)
- North, South, and East Indian Kundali charts + 16 Shodashvargas
- Vimshottari, Tribhagi, Yogini Dashas, Ashtakavarga, Shadbala, KP, Jaimini, Varshaphal, Matchmaking
- Legacy `.JKD` (MS Jet 3.5) and `.jkp` / `.json` database import/export
- Native offline vector PDF & HTML/SVG reports with customizable watermark
EOF

INSTALLED_KB="$(du -sk "${STAGE_DEB}/usr" | awk '{print $1}')"

cat > "${STAGE_DEB}/DEBIAN/control" <<EOF
Package: ${PKG_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_KB}
Depends: libc6, libgcc-s1, libx11-6, libxcb1, libxkbcommon0, libwayland-client0, libgl1
Recommends: zenity, fonts-noto-core
Maintainer: Astro Explorer <local@astro-explorer.local>
Description: Offline Vedic Astrology Suite for Linux
 Astro Explorer is a 100% offline Vedic astrology desktop application built in
 Rust with North, South, and East Indian Kundali charts, 16 divisional charts,
 Vimshottari/Tribhagi/Yogini Dashas, Ashtakavarga, Shadbala, KP & Jaimini
 systems, Varshaphal, Ashtakoota matchmaking, legacy .JKD/.JKP database
 support, customizable watermark, and native PDF/HTML export.
EOF

cat > "${STAGE_DEB}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 755 "${STAGE_DEB}/DEBIAN/postinst"

cat > "${STAGE_DEB}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 755 "${STAGE_DEB}/DEBIAN/postrm"

dpkg-deb --root-owner-group --build "${STAGE_DEB}" "${DIST}/${PKG_NAME}_${VERSION}_amd64.deb"

# ── 2. Portable Universal Linux Tarball (.tar.gz) ──
mkdir -p "${STAGE_TAR}/icons"
install -m 755 "${BIN}" "${STAGE_TAR}/${PKG_NAME}"
install -m 755 "${ROOT}/packaging/install.sh" "${STAGE_TAR}/install.sh"
install -m 755 "${ROOT}/packaging/uninstall.sh" "${STAGE_TAR}/uninstall.sh"
install -m 644 "${ROOT}/packaging/${PKG_NAME}.desktop" "${STAGE_TAR}/${PKG_NAME}.desktop"
install -m 644 "${ROOT}/assets/${PKG_NAME}.svg" "${STAGE_TAR}/icons/${PKG_NAME}.svg"
for sz in 32 48 64 128 256 512; do
  install -m 644 "${ROOT}/assets/icon_${sz}.png" "${STAGE_TAR}/icons/icon_${sz}.png"
done

tar -C "${ROOT}/target/pkg_tar" -czf "${DIST}/${PKG_NAME}-${VERSION}-linux-x86_64.tar.gz" "${PKG_NAME}-${VERSION}-linux-x86_64"

echo "Built installers:"
ls -lh "${DIST}"
