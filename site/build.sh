#!/bin/sh
# Puts the website together: the pages in this folder, plus the pictures the README uses. Usage: site/build.sh <output folder>
set -e
cd "$(dirname "$0")/.."
out="${1:?give an output folder}"
mkdir -p "$out/img"
cp site/*.html site/*.css site/*.js site/*.svg site/sitemap.xml "$out/"
cp assets/anything.svg assets/anything.ico "$out/img/"
for f in $(grep -oh 'img/[a-z0-9-]*\.png' site/*.html | sort -u); do cp "docs/images/${f#img/}" "$out/img/"; done
