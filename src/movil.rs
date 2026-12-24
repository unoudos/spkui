//! Página de prueba del móvil (Android e iOS) y el comando Rust que llama con __spkui.invoke.
use std::sync::atomic::{AtomicU32, Ordering};

pub fn arrancar() {
    static LLAMADAS: AtomicU32 = AtomicU32::new(0);
    crate::api::command("saludo", |a| {
        let n = LLAMADAS.fetch_add(1, Ordering::Relaxed) + 1;
        let de = a["de"].as_str().unwrap_or("?");
        Ok(crate::json!(format!("Rust en {} saluda a {de} (llamada {n})", std::env::consts::OS)))
    });
    if let Err(e) = crate::api::run_html(include_str!("movil.html"), &Default::default()) {
        eprintln!("[spkui] {e}");
    }
}
