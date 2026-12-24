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
mkdir -p target/site-smoke
./target/release/payer-drift demo --csv --out target/site-smoke/demo.csv >/dev/null
./target/release/payer-drift demo --contract --out target/site-smoke/fees.csv >/dev/null
./target/release/payer-drift demo --sent --out target/site-smoke/sent.837 >/dev/null
./target/release/payer-drift demo --acks --out target/site-smoke/acks >/dev/null
./target/release/payer-drift match --demo --json >target/site-smoke/matching.json
node scripts/engine-smoke.mjs docs/engine.wasm target/site-smoke/demo.csv target/site-smoke/fees.csv target/site-smoke/sent.837 target/site-smoke/acks/*.x12 --expect-drifts 6 --expect-underpaid 3 \
  --expect-matching "$(node -p 'require("./target/site-smoke/matching.json").patterns.length')" \
  --expect-rejected "$(node -p 'require("./target/site-smoke/matching.json").acks.rejected')" >/dev/null

echo "docs/index.html $(du -h docs/index.html | cut -f1), docs/engine.wasm $(du -h docs/engine.wasm | cut -f1)"
