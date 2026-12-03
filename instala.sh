#!/usr/bin/env bash
# Prepara todo lo necesario para compilar y usar spkui en Linux y macOS, y lo compila.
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
echo "== cargo build --release --features sql"
cargo build --release --features sql

EXT=so; [ "$OS" = "Darwin" ] && EXT=dylib
echo
echo "Listo: target/release/libspkui.$EXT"
echo "Ahora:  c/ui/compila.sh  (ejemplo en C)   ·   python/examples/ui_contador.py   ·   go/compila.txt"
echo "Opcional según lo que uses: Python 3, Go, PHP, Julia, V. (Bun ya queda instalado; reabre la terminal para tenerlo en el PATH.)"

# 5) Android (opcional):  ./instala.sh android
#    Deja JDK 17 + Android SDK (plataforma 35, build-tools) para compilar spkui-android y los .apk de Spork (#@kt).
#    Gradle y el plugin de Kotlin los descarga solo el gradlew del proyecto.
if [ "${1:-}" = "android" ]; then
  echo "== Android: JDK 17 y SDK"
  if [ "$OS" = "Linux" ] && command -v apt-get >/dev/null; then sudo apt-get install -y openjdk-17-jdk unzip
  elif [ "$OS" = "Darwin" ]; then command -v brew >/dev/null && brew install --quiet openjdk@17 || echo "Instala JDK 17 (brew install openjdk@17)"
  fi
  export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
  if [ ! -x "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" ]; then
    mkdir -p "$ANDROID_HOME/cmdline-tools"
    P=linux; [ "$OS" = "Darwin" ] && P=mac
    curl -fL "https://dl.google.com/android/repository/commandlinetools-${P}-11076708_latest.zip" -o /tmp/cmdtools.zip
    unzip -q -o /tmp/cmdtools.zip -d "$ANDROID_HOME/cmdline-tools"
    rm -rf "$ANDROID_HOME/cmdline-tools/latest"; mv "$ANDROID_HOME/cmdline-tools/cmdline-tools" "$ANDROID_HOME/cmdline-tools/latest"
  fi
  yes | "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" --licenses >/dev/null || true
  "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" "platform-tools" "platforms;android-35" "build-tools;35.0.0"
  echo "Listo. En spkui-android crea local.properties con:  sdk.dir=$ANDROID_HOME"
  echo "Compilar:  cd ../spkui-android && ./gradlew assembleDebug"
fi
