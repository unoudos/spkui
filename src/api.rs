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

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub use serde_json::{json, Value};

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
    pub transparent: bool,
    pub fullscreen: bool,
    /// Icono de la ventana (.ico/.png). Sin él, el de spkui.
    pub icon: Option<PathBuf>,
    /// Tamaño mínimo de la ventana (ancho, alto).
    pub min_size: Option<(u32, u32)>,
    /// Posición inicial (x, y). Sin ella, la elige el sistema.
    pub position: Option<(i32, i32)>,
    /// Argumentos que recibe la página en `window.__spkui_args` (por ejemplo, los archivos a abrir).
    pub args: Vec<String>,
    /// Carpeta de datos de la app (las bases SQLite de la feature `sql`). Por defecto, `base_dir`.
    pub data_dir: Option<PathBuf>,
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
            transparent: false,
            fullscreen: false,
            icon: None,
            min_size: None,
            position: None,
            args: Vec::new(),
            data_dir: None,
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
    cfg.transparent = o.transparent;
    cfg.fullscreen = o.fullscreen;
    cfg.icon_path = o.icon.clone();
    if let Some((w, h)) = o.min_size { cfg.min_width = w; cfg.min_height = h; }
    if let Some((x, y)) = o.position { cfg.x = Some(x); cfg.y = Some(y); }
    cfg.args = o.args.clone();
    #[cfg(feature = "sql")]
    crate::sql::init(o.data_dir.clone().or_else(|| o.base_dir.clone()));
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::launch_window(html.to_string(), cfg))) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(Error::Window(e.to_string())),
        Err(_) => {
            crate::ffi::set_eval(None);
            Err(Error::Panic)
        }
    }
}

// ── Comandos propios desde Rust ────────────────────────────────────────────────

type CommandFn = Arc<dyn Fn(&Value) -> Result<Value, String> + Send + Sync>;
static COMMANDS: Mutex<Option<HashMap<String, CommandFn>>> = Mutex::new(None);

/// Registra un comando que la página llama con `__spkui.invoke("nombre", args)`.
/// `args` es el JSON que manda la página; devuelve el resultado (JSON) o un mensaje de error.
/// Se puede llamar antes o después de `run_html`; un comando con el mismo nombre se sustituye.
///
/// ```no_run
/// spkui::command("suma", |a| Ok(spkui::json!(a["a"].as_i64().unwrap_or(0) + a["b"].as_i64().unwrap_or(0))));
/// ```
pub fn command<F>(name: &str, f: F)
where
    F: Fn(&Value) -> Result<Value, String> + Send + Sync + 'static,
{
    if let Ok(mut g) = COMMANDS.lock() {
        g.get_or_insert_with(HashMap::new).insert(name.to_string(), Arc::new(f));
    }
}

pub(crate) fn run_command(name: &str, args: &Value) -> Option<Result<Value, String>> {
    let f = COMMANDS.lock().ok()?.as_ref()?.get(name)?.clone();
    Some(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(args))).unwrap_or_else(|_| Err(format!("el comando {name} falló (pánico)"))))
}
