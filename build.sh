#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
for tool in cargo rustup wasm-tools curl zip; do command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }; done
rustup target add wasm32-unknown-unknown
mkdir -p wit dist
if ! grep -q "package craft:plugin@0.2.0;" wit/plugin.wit 2>/dev/null; then
  curl -fL 'https://raw.githubusercontent.com/tangency-labs/solidcraft/v0.64.0/crates/craft-plugin/wit/plugin.wit' -o wit/plugin.wit
fi
grep -q 'package craft:plugin@0.2.0;' wit/plugin.wit
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/ball_chain_lab.wasm -o ball-chain-lab/plugin.wasm
wasm-tools validate ball-chain-lab/plugin.wasm
if command -v solidcraft-cli >/dev/null; then solidcraft-cli plugin check ball-chain-lab; solidcraft-cli plugin test ball-chain-lab --require-cases; else echo 'SolidCraft CLI missing: host validation not performed.'; fi
rm -f dist/ball-chain-lab-0.5.0.zip
(cd ball-chain-lab && zip -r ../dist/ball-chain-lab-0.5.0.zip plugin.json plugin.wasm icons images User-Guide.html)
zip -r dist/ball-chain-lab-0.5.0.zip LICENSE LICENSE-SOLIDCRAFT-MIT THIRD-PARTY-NOTICES.md licenses
cp ball-chain-lab/User-Guide.html dist/User-Guide.html
printf '\nInstallable archive: %s/dist/ball-chain-lab-0.5.0.zip\n' "$PWD"
