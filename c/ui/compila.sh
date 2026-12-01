#!/usr/bin/env bash
# Compila demo_ui.c en Linux y macOS (en Windows: compila.cmd).
# Primero: cargo build --release   (en la carpeta spkui, deja libspkui.so / libspkui.dylib en target/release)
# Uso:  ./compila.sh          -> demo_ui
#       ./compila.sh debug    -> demo_ui_debug con -g (los avisos [spkui-ui] salen por la terminal)
set -euo pipefail
cd "$(dirname "$0")"
LIB=../../target/release
case "$(uname -s)" in
  Darwin) EXT=dylib ;;
  *)      EXT=so ;;
esac
[ -f "$LIB/libspkui.$EXT" ] || { echo "Falta $LIB/libspkui.$EXT: ejecuta antes 'cargo build --release'"; exit 1; }

OUT=demo_ui; FLAGS="-O2"
if [ "${1:-}" = "debug" ]; then OUT=demo_ui_debug; FLAGS="-g -O0"; fi

${CC:-cc} $FLAGS -Wall demo_ui.c -I. -L"$LIB" -lspkui -lm -Wl,-rpath,"$(cd "$LIB" && pwd)" -o "$OUT"
echo "OK - ejecuta ./$OUT   (si sale en blanco en Linux: NO_DMABUF)"
