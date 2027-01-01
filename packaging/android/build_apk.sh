#!/usr/bin/env bash
# Build Astro Explorer universal Android APK (arm64 + x86_64 for phones, tablets & Chromebooks).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DIST="${ROOT}/dist"

if ! command -v cargo-apk >/dev/null 2>&1; then
  echo "Missing cargo-apk. Install with: cargo install --locked cargo-apk"
  exit 1
fi
if [[ -z "${ANDROID_HOME:-}" && -z "${ANDROID_SDK_ROOT:-}" ]]; then
  echo "Missing ANDROID_HOME / ANDROID_SDK_ROOT (Android SDK)."
  exit 1
fi

export PATH="${HOME}/.cargo/bin:${PATH}"
cd "${ROOT}"

echo "ANDROID_HOME=${ANDROID_HOME:-unset}"
echo "ANDROID_SDK_ROOT=${ANDROID_SDK_ROOT:-unset}"
echo "ANDROID_NDK_ROOT=${ANDROID_NDK_ROOT:-unset}"
echo "JAVA_HOME=${JAVA_HOME:-unset}"

rustup target add aarch64-linux-android x86_64-linux-android
cargo apk build --release --lib

mkdir -p "${DIST}"
APK_SRC="$(find "${ROOT}/target" -path "*/apk/*.apk" | head -n 1)"
if [[ -n "${APK_SRC}" ]]; then
  cp "${APK_SRC}" "${DIST}/AstroExplorer-5.0.0-android-universal.apk"
  echo "Built: ${DIST}/AstroExplorer-5.0.0-android-universal.apk"
  ls -lh "${DIST}/AstroExplorer-5.0.0-android-universal.apk"
else
  echo "APK not found under target/" >&2
  find "${ROOT}/target" -name "*.apk" || true
  exit 1
fi
