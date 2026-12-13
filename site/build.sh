#!/bin/sh
# Puts the website together: the pages in this folder, the pictures the README uses, and the converter (src/web.rs
# built for the browser; needs "rustup target add wasm32-wasip1"). Usage: site/build.sh <output folder>
set -e
cd "$(dirname "$0")/.."
out="${1:?give an output folder}"
mkdir -p "$out/img"
cargo build --release --locked --features web --target wasm32-wasip1 --bin gta6save-web
cp target/wasm32-wasip1/release/gta6save-web.wasm "$out/convert.wasm"
cp site/*.html site/*.css site/*.js site/*.svg site/sitemap.xml "$out/"
cp assets/anything.svg assets/anything.ico "$out/img/"
for f in $(grep -oh 'img/[a-z0-9-]*\.png' site/*.html | sort -u); do cp "docs/images/${f#img/}" "$out/img/"; done
