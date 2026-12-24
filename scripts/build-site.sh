#!/usr/bin/env bash
# Build the live demo in docs/ for GitHub Pages: the dashboard with the demo
# report embedded, and the browser engine (Rust compiled to WebAssembly) that
# reads visitors' own 835s and CSVs without uploading them.
set -euo pipefail
cd "$(dirname "$0")/.."

rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --release
cargo build --profile wasm --target wasm32-unknown-unknown -p payer-drift-wasm

./target/release/payer-drift export --demo --out docs/index.html
cp target/wasm32-unknown-unknown/wasm/payer_drift_wasm.wasm docs/engine.wasm
node scripts/engine-smoke.mjs docs/engine.wasm examples/template.csv examples/meridian-2026-03-10.835 >/dev/null
node scripts/engine-smoke.mjs docs/engine.wasm --demo-claims examples/claims-sample.837 >/dev/null

echo "docs/index.html $(du -h docs/index.html | cut -f1), docs/engine.wasm $(du -h docs/engine.wasm | cut -f1)"
