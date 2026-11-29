//! API C de vspk como librería (vspk.dll / libvspk.so / libvspk.dylib).
//!
//! Uso típico desde otro lenguaje (en el HILO PRINCIPAL, como el mainloop() de tkinter):
//!     vspk_set_message_callback(cb, NULL);      // opcional: recibir vspk_emit(...) de la página
//!     vspk_run_html(html, "Título", 800, 600, ".", 0);   // bloquea hasta que se cierra la ventana
//!
//! Desde la página:  vspk_emit("clic", {n: 1})  → llega al callback como (nombre, json).
//! Desde el programa (otro hilo o dentro del callback):  vspk_eval("document.title='x'")
//!
//! Códigos de retorno: 0 ok · -1 no hay ventana · -2 argumento nulo · -3 candado envenenado
//!                     -4 error al crear la ventana · -5 pánico interno (capturado)

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

pub type MessageCb = extern "C" fn(name: *const c_char, data: *const c_char, user: *mut c_void);

static EVAL: Mutex<Option<Sender<String>>> = Mutex::new(None);
static CALLBACK: Mutex<Option<(MessageCb, usize)>> = Mutex::new(None);
/// Manejador de Rust (crate::api::on_message); se llama antes que el callback C.
pub(crate) static RUST_HANDLER: Mutex<Option<Arc<dyn Fn(&str, &str) + Send + Sync>>> = Mutex::new(None);

/// La ventana registra aquí su canal de JS pendiente mientras está abierta.
pub(crate) fn set_eval(tx: Option<Sender<String>>) {
    if let Ok(mut g) = EVAL.lock() { *g = tx; }
}

/// La página llamó a vspk_emit(nombre, datos): se reenvía al callback del programa anfitrión.
pub(crate) fn host_message(name: &str, data: &str) {
    let rh = RUST_HANDLER.lock().ok().and_then(|g| g.clone());
    if let Some(h) = rh {
        let _ = catch_unwind(AssertUnwindSafe(|| h(name, data)));
    }
    let cb = CALLBACK.lock().ok().and_then(|g| *g);
    if let Some((f, user)) = cb {
        let n = CString::new(name.replace('\0', "")).unwrap_or_default();
        let d = CString::new(data.replace('\0', "")).unwrap_or_default();
        let _ = catch_unwind(AssertUnwindSafe(|| f(n.as_ptr(), d.as_ptr(), user as *mut c_void)));
    }
}

unsafe fn opt_str(p: *const c_char) -> Option<String> {
    if p.is_null() { None } else { Some(CStr::from_ptr(p).to_string_lossy().into_owned()) }
}

pub(crate) fn send_js(js: String) -> c_int {
    match EVAL.lock() {
        Ok(g) => match g.as_ref() {
            Some(tx) => if tx.send(js).is_ok() { 0 } else { -1 },
            None => -1,
        },
        Err(_) => -3,
    }
}

#[no_mangle]
pub extern "C" fn vspk_version() -> *const c_char {
    concat!("vspk-dll ", env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

/// Registra (o quita, con NULL) el callback que recibe los vspk_emit() de la página.
#[no_mangle]
pub extern "C" fn vspk_set_message_callback(cb: Option<MessageCb>, user: *mut c_void) {
    if let Ok(mut g) = CALLBACK.lock() { *g = cb.map(|f| (f, user as usize)); }
}

/// Ejecuta JS en la página. Seguro desde cualquier hilo; no espera el resultado.
#[no_mangle]
pub unsafe extern "C" fn vspk_eval(js: *const c_char) -> c_int {
    match opt_str(js) { Some(js) => send_js(js), None => -2 }
}

/// Pide cerrar la ventana (hace volver a vspk_run_html).
#[no_mangle]
pub extern "C" fn vspk_close() -> c_int {
    send_js("window.ipc.postMessage(JSON.stringify({cmd:\"close\"}))".to_string())
}

/// Abre una ventana con ese HTML y NO vuelve hasta que se cierra. Llamar desde el hilo principal.
/// flags: 1 = devtools · 2 = sin bordes · 4 = siempre encima · 8 = (solo Linux) WEBKIT_DISABLE_DMABUF_RENDERER=1,
/// para el WebKitGTK que se queda en blanco con algunas NVIDIA.   base_dir: carpeta de assets (NULL = ".")
#[no_mangle]
pub unsafe extern "C" fn vspk_run_html(
    html: *const c_char, title: *const c_char, width: u32, height: u32,
    base_dir: *const c_char, flags: u32,
) -> c_int {
    let Some(html) = opt_str(html) else { return -2 };
    #[cfg(target_os = "linux")]
    if flags & 8 != 0 && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    let mut cfg = crate::WinConfig::default();
    if let Some(t) = opt_str(title) { cfg.title = t; }
    if width > 0 { cfg.width = width; }
    if height > 0 { cfg.height = height; }
    if let Some(d) = opt_str(base_dir) { cfg.spk_dir = d.into(); }
    cfg.devtools = flags & 1 != 0;
    cfg.frameless = flags & 2 != 0;
    cfg.always_on_top = flags & 4 != 0;
    match catch_unwind(AssertUnwindSafe(|| crate::launch_window(html, cfg, None))) {
        Ok(Ok(())) => 0,
        Ok(Err(e)) => { eprintln!("[vspk] error al crear la ventana: {e}"); -4 }
        Err(_) => { set_eval(None); -5 }
    }
}

/// Abre un .htv / .spk / .wsk en este proceso y NO vuelve hasta que se cierra la ventana.
/// Compilar código Spork requiere spork.exe en PATH o SPORK_EXE=ruta (un .htv que ya es HTML no lo necesita).
/// Mismos flags y códigos que vspk_run_html; -4 si falla compilar/abrir (el motivo sale por stderr).
#[no_mangle]
pub unsafe extern "C" fn vspk_open(path: *const c_char, flags: u32) -> c_int {
    let Some(path) = opt_str(path) else { return -2 };
    #[cfg(target_os = "linux")]
    if flags & 8 != 0 && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    match catch_unwind(AssertUnwindSafe(|| crate::open_path(std::path::Path::new(&path), flags))) {
        Ok(Ok(())) => 0,
        Ok(Err(e)) => { eprintln!("[vspk] {e}"); -4 }
        Err(_) => { set_eval(None); -5 }
    }
}

/// Como `vspk --config ventana.json`: lee un JSON con { file, title, width, height, icon, devtools, ... } y abre la ventana
/// en este proceso. Es lo que usa el compilador de Spork (spork --config …). Bloquea hasta que se cierra; códigos como vspk_open.
#[no_mangle]
pub unsafe extern "C" fn vspk_open_config(config_path: *const c_char) -> c_int {
    let Some(path) = opt_str(config_path) else { return -2 };
    match catch_unwind(AssertUnwindSafe(|| crate::open_config(std::path::Path::new(&path)))) {
        Ok(Ok(())) => 0,
        Ok(Err(e)) => { eprintln!("[vspk] {e}"); -4 }
        Err(_) => { set_eval(None); -5 }
    }
}
