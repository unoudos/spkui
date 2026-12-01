//! API de Rust: `use spkui;` y abrir una ventana con HTML, sin pasar por la interfaz C.
//!
//! ```no_run
//! fn main() -> Result<(), spkui::Error> {
//!     spkui::on_message(|name, data| {
//!         println!("{name} {data}");
//!         spkui::eval("document.title = 'recibido'");
//!     });
//!     spkui::run_html("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>",
//!                    &spkui::Options { title: "Demo".into(), width: 400, height: 300, ..Default::default() })
//! }
//! ```
//! `run_html` bloquea hasta que se cierra la ventana y debe llamarse desde el hilo principal.
//! `eval` y `close` se pueden llamar desde otros hilos o dentro del manejador de mensajes.
//! Desde la página: `spkui_emit("nombre", datos)` llega a `on_message(|nombre, json| ...)`.

use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug)]
pub enum Error {
    /// No se pudo crear la ventana.
    Window(String),
    /// Pánico interno capturado al abrir la ventana.
    Panic,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Window(e) => write!(f, "no se pudo crear la ventana: {e}"),
            Error::Panic => write!(f, "pánico interno de spkui"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Debug)]
pub struct Options {
    pub title: String,
    pub width: u32,
    pub height: u32,
    /// Carpeta de assets que se sirve junto al HTML (por defecto, la actual).
    pub base_dir: Option<PathBuf>,
    pub devtools: bool,
    pub frameless: bool,
    pub always_on_top: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            title: "spkui".into(),
            width: 800,
            height: 600,
            base_dir: None,
            devtools: false,
            frameless: false,
            always_on_top: false,
        }
    }
}

/// Registra el manejador de los `spkui_emit(nombre, datos)` de la página (datos = JSON como texto).
pub fn on_message<F: Fn(&str, &str) + Send + Sync + 'static>(f: F) {
    if let Ok(mut g) = crate::ffi::RUST_HANDLER.lock() {
        *g = Some(Arc::new(f));
    }
}

/// Ejecuta JS en la página. `false` si no hay ventana abierta.
pub fn eval(js: &str) -> bool {
    crate::ffi::send_js(js.to_string()) == 0
}

/// Pide cerrar la ventana (hace volver a `run_html`).
pub fn close() -> bool {
    crate::ffi::send_js("window.ipc.postMessage(JSON.stringify({cmd:\"close\"}))".to_string()) == 0
}

/// Abre la ventana y NO vuelve hasta que se cierra. Llamar desde el hilo principal.
pub fn run_html(html: &str, o: &Options) -> Result<(), Error> {
    let mut cfg = crate::WinConfig::default();
    cfg.title = o.title.clone();
    if o.width > 0 { cfg.width = o.width; }
    if o.height > 0 { cfg.height = o.height; }
    if let Some(d) = &o.base_dir { cfg.spk_dir = d.clone(); }
    cfg.devtools = o.devtools;
    cfg.frameless = o.frameless;
    cfg.always_on_top = o.always_on_top;
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::launch_window(html.to_string(), cfg, None))) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(Error::Window(e.to_string())),
        Err(_) => {
            crate::ffi::set_eval(None);
            Err(Error::Panic)
        }
    }
}
