#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p build/web
# Reuse the portable engine and its normal Session implementation. Only transport changes.
sed '/^#!\[dialect(Rust)\]/d' src/metrics.rt >build/web/metrics.rs
sed -n '/^const RULES:/,/^fn main()/p' src/main.rt | sed '$d' >build/web/engine.rs
cp web/bridge.rs build/web/
rustc --edition=2024 --crate-type cdylib --target wasm32-unknown-unknown \
    -C opt-level=s -C panic=abort -C strip=symbols build/web/bridge.rs -o web/site/research.wasm
cp LICENSE web/site/LICENSE.txt
chmod 644 web/site/research.wasm
