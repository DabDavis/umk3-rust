#!/bin/sh
# The wasm build alone (web/build.sh calls it): nightly, because the game
# catches panics (a rewrite that gives up, the wide-screen pass) and the
# stable wasm std is built panic=abort; std is rebuilt with unwinding and
# WebAssembly exception handling. The stack is 64 MiB, as the native game
# thread's (rewrites call deep).
set -e
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export TMPDIR="${TMPDIR:-$PWD/target/tmp}"
mkdir -p "$TMPDIR"
RUSTFLAGS="-C panic=unwind -C target-feature=+exception-handling,+simd128 -C link-arg=-zstack-size=67108864" \
    cargo +nightly build -Zbuild-std=std,panic_unwind --release --target wasm32-unknown-unknown -p umk3-web
