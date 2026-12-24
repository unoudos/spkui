# spkui en móvil (experimento)

El mismo núcleo Rust (wry + tao) en Android e iOS. Página de prueba: `src/movil.html`.

**Android:** abrir `movil/android` en Android Studio y Run con el emulador x86_64.
La `.so` no va en git; se genera con el NDK (`cargo build --release --lib --target x86_64-linux-android`)
y se copia a `movil/android/app/src/main/jniLibs/x86_64/`.
Los `.kt` de `java/dev/spork/movil` (salvo MainActivity) los genera wry: regenerarlos al cambiar de versión.

**iOS:** workflow `.github/workflows/ios.yml` (solo simulador). Mirar `captura.png` en el artefacto.

Pendiente: diálogos, portapapeles y notificaciones (`src/stubs_movil.rs`), arm64 para móvil real.

`movil/tao` es tao 0.38.0 (Apache-2.0) con un arreglo para iOS en `src/platform_impl/ios` (buscar `app_exists`).
Quitarlo cuando tao lo corrija.
