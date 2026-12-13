#!/bin/sh
# Publishes web/dist (build.sh's output): the build's directory first, then
# the page that names it. Builds older than two days, past the newest three,
# are removed. UMK3_WEB_DEST is the destination in rsync syntax
# (default: https://texturepacks.art/umk3/ on 10.8.0.1).
set -e
cd "$(dirname "$0")/dist"
DEST="${UMK3_WEB_DEST:-10.8.0.1:/home/sdg/www/tpacks.art/umk3/}"
DEST="${DEST%/}/"
BUILD="$(cat build.txt 2>/dev/null)"
[ -n "$BUILD" ] && [ -d "v/$BUILD" ] || { echo "no build in web/dist: run web/build.sh" >&2; exit 1; }
for f in "v/$BUILD"/*.js "v/$BUILD"/*.wasm index.html levels.html; do gzip -9 -k -f "$f"; done
rsync -aR "v/$BUILD/" "$DEST"
rsync -a app sw.js "$DEST"
rsync -a index.html index.html.gz levels.html levels.html.gz "$DEST"
# (What is new, last: the pages open are told of it.)
rsync -a news.json "$DEST"
echo "published build $BUILD to $DEST"
PRUNE='cd "$1" && [ -d v ] || exit 0
ls -1t v | tail -n +4 | while read -r b; do
    case "$b" in *[!0-9a-f]* | "") continue ;; esac
    [ "$b" = "$2" ] && continue
    [ -n "$(find "v/$b" -maxdepth 0 -mmin +2880)" ] && rm -rf "v/$b" && echo "removed build $b"
done
true'
case "$DEST" in
    *:*) ssh "${DEST%%:*}" sh -s -- "${DEST#*:}" "$BUILD" <<END
$PRUNE
END
    ;;
    *) sh -s -- "$DEST" "$BUILD" <<END
$PRUNE
END
    ;;
esac
