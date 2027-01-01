#!/usr/bin/env bash
# Cross-compile Astro Explorer for Windows x64 from Linux.
# Requires: sudo apt install mingw-w64 nsis
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DIST="${ROOT}/dist"
VERSION="5.0.0"

if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  echo "Missing x86_64-w64-mingw32-gcc. Install with:"
  echo "  sudo apt install mingw-w64 nsis"
  exit 1
fi

export PATH="${HOME}/.cargo/bin:${PATH}"
cd "${ROOT}"

rustup target add x86_64-pc-windows-gnu
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --release --target x86_64-pc-windows-gnu

mkdir -p "${DIST}"
rm -rf "${ROOT}/target/pkg_win"
mkdir -p "${ROOT}/target/pkg_win"
cp "${ROOT}/target/x86_64-pc-windows-gnu/release/horoexplorer-rs.exe" "${ROOT}/target/pkg_win/astro-explorer.exe"
cp "${ROOT}/assets/astro-explorer.ico" "${ROOT}/target/pkg_win/astro-explorer.ico"

(cd "${ROOT}/target/pkg_win" && zip -q -r "${DIST}/AstroExplorer-${VERSION}-windows-x64.zip" .)
echo "Built: ${DIST}/AstroExplorer-${VERSION}-windows-x64.zip"

if command -v makensis >/dev/null 2>&1; then
  makensis "${ROOT}/packaging/windows/astro-explorer.nsi"
  echo "Built: ${DIST}/AstroExplorer-${VERSION}-Setup.exe"
else
  echo "Note: install 'nsis' to also generate AstroExplorer-${VERSION}-Setup.exe"
fi
