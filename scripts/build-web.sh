#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
WEB_OUT_DIR="${1:-$ROOT_DIR/../hikaru-openlive-web}"

cargo build --manifest-path "$ROOT_DIR/Cargo.toml" -p hikaru_gui --lib --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir "$WEB_OUT_DIR" "$ROOT_DIR/target/wasm32-unknown-unknown/release/hikaru_gui.wasm"

ls -lh "$WEB_OUT_DIR/hikaru_gui.js" "$WEB_OUT_DIR/hikaru_gui_bg.wasm"
