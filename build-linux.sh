#!/usr/bin/env bash
# Compila libspkui.so (y el ejecutable spkui) en Linux. Desde WSL también vale.
#
# Paquetes (Debian/Ubuntu). Si cargo se queja de otra librería, instálala y repite:
#   sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev \
#        libssl-dev libdbus-1-dev libxdo-dev libayatana-appindicator3-dev
# Y Rust:  curl https://sh.rustup.rs -sSf | sh
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --features sql
cp -f target/release/libspkui.so python/ 2>/dev/null || true
echo "Listo: target/release/libspkui.so  (copiada también a python/)"
echo "Probar:  cd python && python3 demo_contador.py        (si sale en blanco: NO_DMABUF=8 en flags)"
