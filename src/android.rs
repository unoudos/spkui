//! Entrada de spkui en Android (experimento): la Activity de Java carga libspkui.so y llama a `main`.
//! Sin más, abre la página de prueba. Con la feature `spk-app` es la ventana de las apps `#@kt-and` de spk.
#[cfg(not(feature = "spk-app"))]
fn main() {
    crate::movil::arrancar();
}

/// La MainActivity deja `index.html` y los assets en `SPKUI_DIR` antes de arrancar.
#[cfg(feature = "spk-app")]
fn main() {
    let dir = std::path::PathBuf::from(std::env::var("SPKUI_DIR").unwrap_or_default());
    let html = std::fs::read_to_string(dir.join("index.html"))
        .unwrap_or_else(|e| format!("<h1>spkui: no encuentro index.html ({e})</h1>"));
    let opciones = crate::api::Options { base_dir: Some(dir), ..Default::default() };
    if let Err(e) = crate::api::run_html(&html, &opciones) {
        eprintln!("[spkui] {e}");
    }
}

// Las macros generan las funciones JNI (no_mangle); tienen que ir dentro de una función.
#[cfg(not(feature = "spk-app"))]
#[allow(dead_code)]
fn enlaces() {
    tao::android_binding!(dev_spork, movil, Rust, wry::android_setup, main, tao);
    wry::android_binding!(dev_spork, movil, wry);
}

#[cfg(feature = "spk-app")]
#[allow(dead_code)]
fn enlaces() {
    tao::android_binding!(app, spork, Rust, wry::android_setup, main, tao);
    wry::android_binding!(app, spork, wry);
}
