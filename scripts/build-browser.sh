#!/usr/bin/env bash
set -eu
FLEX_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$FLEX_ROOT"
# Requires wasm32-unknown-unknown and wasm-bindgen-cli matching Cargo.lock.
CARGO_PROFILE_RELEASE_STRIP=none cargo build --lib --release --target wasm32-unknown-unknown --locked
wasm-bindgen --target no-modules --out-dir browser-preview/web/pkg --no-typescript target/wasm32-unknown-unknown/release/flex_tft.wasm
node scripts/package-web.mjs
