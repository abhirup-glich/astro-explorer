#!/usr/bin/env bash
# Build Astro Explorer .app bundle and .dmg installer on macOS (Apple Silicon or Intel).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DIST="${ROOT}/dist"
VERSION="5.0.0"
APP_NAME="Astro Explorer"
APP_DIR="${ROOT}/target/pkg_mac/${APP_NAME}.app"
DMG_STAGE="${ROOT}/target/pkg_mac/dmg_root"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "This script must run on macOS (or via .github/workflows/release.yml)."
  exit 1
fi

export PATH="${HOME}/.cargo/bin:${PATH}"
cd "${ROOT}"
cargo build --release

rm -rf "${ROOT}/target/pkg_mac"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources" "${DIST}" "${DMG_STAGE}"

install -m 755 "${ROOT}/target/release/horoexplorer-rs" "${APP_DIR}/Contents/MacOS/astro-explorer"
install -m 644 "${ROOT}/packaging/macos/Info.plist" "${APP_DIR}/Contents/Info.plist"
install -m 644 "${ROOT}/assets/astro-explorer.icns" "${APP_DIR}/Contents/Resources/astro-explorer.icns"

# Create .app.zip backup archive
(cd "${ROOT}/target/pkg_mac" && ditto -c -k --sequesterRsrc --keepParent "${APP_NAME}.app" "${DIST}/AstroExplorer-${VERSION}-macOS.app.zip")

# Build drag-to-Applications .dmg installer
cp -R "${APP_DIR}" "${DMG_STAGE}/"
ln -s /Applications "${DMG_STAGE}/Applications"
DMG_OUT="${DIST}/AstroExplorer-${VERSION}-macOS.dmg"
rm -f "${DMG_OUT}"
hdiutil create -volname "${APP_NAME}" -srcfolder "${DMG_STAGE}" -ov -format UDZO "${DMG_OUT}"

echo "Built macOS installers:"
ls -lh "${DIST}"
