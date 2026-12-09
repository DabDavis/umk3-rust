#!/bin/sh
# The browser page: web/dist/ gets index.html and v/<build>/ (main.js, the
# AudioWorklet sound.js, umk3.js + umk3_bg.wasm from wasm-bindgen, the icon).
# A build is named by the digest of its files, so its files never change
# under that name and only index.html needs revalidating (web/deploy.sh).
# No ROM data is in dist/: the player picks their own ROM set in the page.
# Needs: rustup's nightly with rust-src (web/build-wasm.sh) and
# wasm-bindgen-cli at the version Cargo.lock pins
# (`cargo install wasm-bindgen-cli --version X`); wasm-opt is used if found.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
web/build-wasm.sh
rm -rf web/dist
STAGE=web/dist/stage
mkdir -p "$STAGE"
wasm-bindgen --target web --no-typescript --out-dir "$STAGE" --out-name umk3 target/wasm32-unknown-unknown/release/umk3_web.wasm
if command -v wasm-opt >/dev/null; then
    wasm-opt -O2 --all-features "$STAGE/umk3_bg.wasm" -o "$STAGE/umk3_bg.wasm"
fi
cp web/page/main.js web/page/sound.js web/page/icon.svg "$STAGE/"
BUILD="$( { (cd "$STAGE" && sha256sum -- *); sha256sum < web/page/index.html; } | sha256sum | cut -c1-12)"
mkdir -p web/dist/v
mv "$STAGE" "web/dist/v/$BUILD"
sed -e "s|src=\"\./main\.js\"|src=\"./v/$BUILD/main.js\"|" -e "s|href=\"\./icon\.svg\"|href=\"./v/$BUILD/icon.svg\"|" web/page/index.html > web/dist/index.html
grep -q "src=\"./v/$BUILD/main.js\"" web/dist/index.html || { echo "web/page/index.html: its script is not ./main.js" >&2; exit 1; }
echo "$BUILD" > web/dist/build.txt
ls -la web/dist "web/dist/v/$BUILD"
