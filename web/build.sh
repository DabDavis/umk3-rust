#!/bin/sh
# The browser page: web/dist/ gets index.html and v/<build>/ (main.js, the
# AudioWorklet sound.js, umk3.js + umk3_bg.wasm from wasm-bindgen, vector
# mode's Web Worker vworker.js + umk3_vworker.js/_bg.wasm, the icon).
# A build is named by the digest of its files, so its files never change
# under that name and only index.html needs revalidating (web/deploy.sh).
# No ROM data is in dist/: the player picks their own ROM set in the page.
# Needs: rustup's nightly with rust-src (web/build-wasm.sh) and
# wasm-bindgen-cli at the version Cargo.lock pins
# (`cargo install wasm-bindgen-cli --version X`); wasm-opt is used if found.
set -e
cd "$(dirname "$0")/.."
# (target/tools: wasm-opt may be put there.)
export PATH="$PWD/target/tools:$HOME/.cargo/bin:$PATH"
web/build-wasm.sh
rm -rf web/dist
STAGE=web/dist/stage
mkdir -p "$STAGE"
wasm-bindgen --target web --no-typescript --out-dir "$STAGE" --out-name umk3 target/wasm32-unknown-unknown/release/umk3_web.wasm
# Vector mode's Web Worker: its own small module (stable std, panic=abort),
# built apart from the game's nightly build.
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --target wasm32-unknown-unknown -p umk3-vworker --target-dir target/vworker
wasm-bindgen --target web --no-typescript --out-dir "$STAGE" --out-name umk3_vworker target/vworker/wasm32-unknown-unknown/release/umk3_vworker.wasm
if command -v wasm-opt >/dev/null; then
    for w in umk3_bg umk3_vworker_bg; do
        # (Only what browsers have: --all-features makes modules they refuse.)
        wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
            --enable-reference-types --enable-multivalue --enable-simd --enable-exception-handling "$STAGE/$w.wasm" -o "$STAGE/$w.wasm"
    done
fi
cp web/page/main.js web/page/report.js web/page/net.js web/page/sound.js web/page/vworker.js web/page/levels.js web/page/icon.svg "$STAGE/"
BUILD="$( { (cd "$STAGE" && sha256sum -- *); cat web/page/index.html web/page/levels.html web/page/sw.js web/page/app/manifest.json | sha256sum; } | sha256sum | cut -c1-12)"
mkdir -p web/dist/v
mv "$STAGE" "web/dist/v/$BUILD"
sed -e "s|src=\"\./main\.js\"|src=\"./v/$BUILD/main.js\"|" -e "s|href=\"\./icon\.svg\"|href=\"./v/$BUILD/icon.svg\"|" web/page/index.html > web/dist/index.html
grep -q "src=\"./v/$BUILD/main.js\"" web/dist/index.html || { echo "web/page/index.html: its script is not ./main.js" >&2; exit 1; }
# The level viewer (levels.html): the same build's files.
sed -e "s|src=\"\./levels\.js\"|src=\"./v/$BUILD/levels.js\"|" -e "s|href=\"\./icon\.svg\"|href=\"./v/$BUILD/icon.svg\"|" web/page/levels.html > web/dist/levels.html
grep -q "src=\"./v/$BUILD/levels.js\"" web/dist/levels.html || { echo "web/page/levels.html: its script is not ./levels.js" >&2; exit 1; }
cp app/news.json web/dist/news.json
# Installing as an app: the manifest and icons, and the service worker that
# keeps this build's files (its name and file list filled in).
mkdir -p web/dist/app
cp web/page/app/manifest.json web/page/app/*.png web/dist/app/
FILES="$(cd "web/dist/v/$BUILD" && ls -1 | sed 's/.*/"&"/' | paste -sd, -)"
sed -e "s|__BUILD__|$BUILD|" -e "s|__FILES__|[$FILES]|" web/page/sw.js > web/dist/sw.js
echo "$BUILD" > web/dist/build.txt
ls -la web/dist "web/dist/v/$BUILD"
