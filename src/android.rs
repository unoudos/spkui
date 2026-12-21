//! Entrada de spkui en Android (experimento): la Activity de Java carga libspkui.so y llama a `main`.
fn main() {
    if let Err(e) = crate::api::run_html(include_str!("movil.html"), &Default::default()) {
        eprintln!("[spkui] {e}");
    }
}

// Las macros generan las funciones JNI (no_mangle); tienen que ir dentro de una función.
#[allow(dead_code)]
fn enlaces() {
    tao::android_binding!(dev_spork, movil, Rust, wry::android_setup, main, tao);
    wry::android_binding!(dev_spork, movil, wry);
}
