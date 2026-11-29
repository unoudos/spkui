#!/usr/bin/env bash
# Prepara todo lo necesario para compilar y usar vspk en Linux y macOS, y lo compila.
# Uso:  ./instala.sh          (pide sudo solo para los paquetes del sistema en Linux)
set -euo pipefail
cd "$(dirname "$0")"

OS="$(uname -s)"
echo "== Sistema: $OS"

# 1) Paquetes del sistema
if [ "$OS" = "Linux" ]; then
  if command -v apt-get >/dev/null; then
    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config curl libwebkit2gtk-4.1-dev libgtk-3-dev \
      libssl-dev libdbus-1-dev libxdo-dev libayatana-appindicator3-dev
  elif command -v dnf >/dev/null; then
    sudo dnf install -y gcc gcc-c++ pkgconf-pkg-config curl webkit2gtk4.1-devel gtk3-devel \
      openssl-devel dbus-devel libxdo-devel libayatana-appindicator-gtk3-devel
  elif command -v pacman >/dev/null; then
    sudo pacman -S --needed --noconfirm base-devel curl webkit2gtk-4.1 gtk3 openssl libxdo libayatana-appindicator
  else
    echo "Distro no reconocida: instala a mano WebKitGTK 4.1, GTK3, OpenSSL, dbus, xdo y ayatana-appindicator (dev)."
  fi
elif [ "$OS" = "Darwin" ]; then
  xcode-select -p >/dev/null 2>&1 || { echo "Instalando las herramientas de línea de comandos de Xcode (sigue la ventana)..."; xcode-select --install || true; }
fi

# 2) Rust
if ! command -v cargo >/dev/null; then
  echo "== Instalando Rust (rustup)"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

# 3) Bun (bindings de TS, IDE de Spork y targets #@kt, #@rs y python)
if ! command -v bun >/dev/null; then
  echo "== Instalando Bun"
  curl -fsSL https://bun.sh/install | bash
  export BUN_INSTALL="${BUN_INSTALL:-$HOME/.bun}"; export PATH="$BUN_INSTALL/bin:$PATH"
fi
[ -f ts/package.json ] && (cd ts && bun install) || true

# 4) Compilar la librería y el ejecutable
echo "== cargo build --release"
cargo build --release

EXT=so; [ "$OS" = "Darwin" ] && EXT=dylib
echo
echo "Listo: target/release/libvspk.$EXT"
echo "Ahora:  c/ui/compila.sh  (ejemplo en C)   ·   python/examples/ui_contador.py   ·   go/compila.txt"
echo "Opcional según lo que uses: Python 3, Go, PHP, Julia, V. (Bun ya queda instalado; reabre la terminal para tenerlo en el PATH.)"
