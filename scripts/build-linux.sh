#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
ARCH=$(uname -m)
rm -rf dist
mkdir -p dist/UNWRAPMYTEXTURE
cp target/release/unwrapmytexture dist/UNWRAPMYTEXTURE/
cp packaging/unwrapmytexture.desktop dist/UNWRAPMYTEXTURE/
cp assets/icon_256.png dist/UNWRAPMYTEXTURE/unwrapmytexture.png
cp README.md dist/UNWRAPMYTEXTURE/
tar -C dist -czf "dist/UNWRAPMYTEXTURE-linux-$ARCH.tar.gz" UNWRAPMYTEXTURE
echo "Done: dist/UNWRAPMYTEXTURE-linux-$ARCH.tar.gz"
