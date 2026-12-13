#!/bin/sh
# Publishes the APK (android/build.sh's) beside the browser page:
# https://texturepacks.art/umk3/umk3-android.apk. APK is the file to send
# (default target/android/umk3-android.apk); UMK3_WEB_DEST as web/deploy.sh's.
set -e
cd "$(dirname "$0")/.."
APK="${1:-target/android/umk3-android.apk}"
DEST="${UMK3_WEB_DEST:-10.8.0.1:/home/sdg/www/tpacks.art/umk3/}"
DEST="${DEST%/}/"
[ -f "$APK" ] || { echo "no APK at $APK: run android/build.sh" >&2; exit 1; }
rsync -a "$APK" "${DEST}umk3-android.apk"
echo "published $APK to ${DEST}umk3-android.apk"
