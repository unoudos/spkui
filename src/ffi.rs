//! API C de spkui como librería (spkui.dll / libspkui.so / libspkui.dylib).
//!
//! Uso típico desde otro lenguaje (en el HILO PRINCIPAL, como el mainloop() de tkinter):
//!     spkui_set_message_callback(cb, NULL);      // opcional: recibir spkui_emit(...) de la página
//!     spkui_run_html(html, "Título", 800, 600, ".", 0);   // bloquea hasta que se cierra la ventana
//!
//! Desde la página:  spkui_emit("clic", {n: 1})  → llega al callback como (nombre, json).
//! Desde el programa (otro hilo o dentro del callback):  spkui_eval("document.title='x'")
//!
//! Códigos de retorno: 0 ok · -1 no hay ventana · -2 argumento nulo · -3 candado envenenado
//!                     -4 error al crear la ventana · -5 pánico interno (capturado)

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

pub type MessageCb = extern "C" fn(name: *const c_char, data: *const c_char, user: *mut c_void);

/// Callback con el id de la ventana que emite (varias ventanas en el mismo proceso).
pub type MessageCbEx = extern "C" fn(window: u64, name: *const c_char, data: *const c_char, user: *mut c_void);

/// Ventanas abiertas: (id, canal de JS pendiente). Cada ventana corre su bucle de eventos en el hilo que llamó a spkui_open*/spkui_run_html*.
static WINDOWS: Mutex<Vec<(u64, Sender<String>)>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
/// Última ventana abierta que sigue viva (destino por defecto de spkui_eval/spkui_close fuera de un callback).
static LAST: AtomicU64 = AtomicU64::new(0);
static CALLBACK: Mutex<Option<(MessageCb, usize)>> = Mutex::new(None);
static CALLBACK_EX: Mutex<Option<(MessageCbEx, usize)>> = Mutex::new(None);
thread_local! {
    /// Ventana cuyo bucle corre en este hilo (dentro de un callback, spkui_eval apunta a ella).
    static CUR: Cell<u64> = Cell::new(0);
    /// Donde escribir el id de la ventana en cuanto se crea (spkui_open_win / spkui_run_html_win).
    static OUT_ID: Cell<usize> = Cell::new(0);
}
/// Manejador de Rust (crate::api::on_message); se llama antes que el callback C.
pub(crate) static RUST_HANDLER: Mutex<Option<Arc<dyn Fn(&str, &str) + Send + Sync>>> = Mutex::new(None);

/// La ventana registra aquí su canal de JS pendiente mientras está abierta (Some) y lo quita al cerrarse (None).
pub(crate) fn set_eval(tx: Option<Sender<String>>) {
    match tx {
        Some(tx) => {
            let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
            if let Ok(mut g) = WINDOWS.lock() { g.push((id, tx)); }
            CUR.with(|c| c.set(id));
            LAST.store(id, Ordering::SeqCst);
            let out = OUT_ID.with(|o| o.replace(0));
            if out != 0 { unsafe { *(out as *mut u64) = id; } }
        }
        None => {
            let id = CUR.with(|c| c.replace(0));
            if id == 0 { return; }
            if let Ok(mut g) = WINDOWS.lock() {
                g.retain(|(i, _)| *i != id);
                if LAST.load(Ordering::SeqCst) == id { LAST.store(g.last().map(|(i, _)| *i).unwrap_or(0), Ordering::SeqCst); }
            }
        }
    }
}

/// La página llamó a spkui_emit(nombre, datos): se reenvía al callback del programa anfitrión.
pub(crate) fn host_message(name: &str, data: &str) {
    let rh = RUST_HANDLER.lock().ok().and_then(|g| g.clone());
    if let Some(h) = rh {
        let _ = catch_unwind(AssertUnwindSafe(|| h(name, data)));
    }
    let cbx = CALLBACK_EX.lock().ok().and_then(|g| *g);
    if let Some((f, user)) = cbx {
        let n = CString::new(name.replace('\0', "")).unwrap_or_default();
        let d = CString::new(data.replace('\0', "")).unwrap_or_default();
        let w = CUR.with(|c| c.get());
        let _ = catch_unwind(AssertUnwindSafe(|| f(w, n.as_ptr(), d.as_ptr(), user as *mut c_void)));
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

/// JS a la ventana de este hilo (dentro de un callback) o, fuera, a la última abierta.
pub(crate) fn send_js(js: String) -> c_int {
    let id = CUR.with(|c| c.get());
    send_js_to(if id != 0 { id } else { LAST.load(Ordering::SeqCst) }, js)
}

/// Despertadores del bucle de eventos de cada ventana: sin ellos, el JS encolado esperaba al siguiente
/// tick de 20 ms del bucle (los dibujos llegaban a golpes de ~20 ms y las animaciones iban a tirones).
static WAKERS: Mutex<Vec<(u64, tao::event_loop::EventLoopProxy<()>)>> = Mutex::new(Vec::new());

pub(crate) fn set_waker(id: u64, p: Option<tao::event_loop::EventLoopProxy<()>>) {
    if let Ok(mut g) = WAKERS.lock() {
        g.retain(|(i, _)| *i != id);
        if let Some(p) = p { g.push((id, p)); }
    }
}

pub(crate) fn send_js_to(id: u64, js: String) -> c_int {
    match WINDOWS.lock() {
        Ok(g) => match g.iter().find(|(i, _)| *i == id) {
            Some((_, tx)) => if tx.send(js).is_ok() {
                if let Ok(w) = WAKERS.lock() { if let Some((_, p)) = w.iter().find(|(i, _)| *i == id) { let _ = p.send_event(()); } }
                0
            } else { -1 },
            None => -1,
        },
        Err(_) => -3,
    }
}

#[no_mangle]
pub extern "C" fn spkui_version() -> *const c_char {
    concat!("spkui ", env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

/// Registra (o quita, con NULL) el callback que recibe los spkui_emit() de la página.
#[no_mangle]
pub extern "C" fn spkui_set_message_callback(cb: Option<MessageCb>, user: *mut c_void) {
    if let Ok(mut g) = CALLBACK.lock() { *g = cb.map(|f| (f, user as usize)); }
}

/// Ejecuta JS en la página. Seguro desde cualquier hilo; no espera el resultado.
#[no_mangle]
pub unsafe extern "C" fn spkui_eval(js: *const c_char) -> c_int {
    match opt_str(js) { Some(js) => send_js(js), None => -2 }
}

/// Pide cerrar la ventana (hace volver a spkui_run_html).
#[no_mangle]
pub extern "C" fn spkui_close() -> c_int {
    send_js("window.ipc.postMessage(JSON.stringify({cmd:\"close\"}))".to_string())
}

/// Abre una ventana con ese HTML y NO vuelve hasta que se cierra. Llamar desde el hilo principal.
/// flags: 1 = devtools · 2 = sin bordes · 4 = siempre encima · 8 = (solo Linux) WEBKIT_DISABLE_DMABUF_RENDERER=1,
/// para el WebKitGTK que se queda en blanco con algunas NVIDIA.   base_dir: carpeta de assets (NULL = ".")
#[no_mangle]
pub unsafe extern "C" fn spkui_run_html(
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
    match catch_unwind(AssertUnwindSafe(|| crate::launch_window(html, cfg))) {
        Ok(Ok(())) => 0,
        Ok(Err(e)) => { eprintln!("[spkui] error al crear la ventana: {e}"); -4 }
        Err(_) => { set_eval(None); -5 }
    }
}

/// Abre una ventana con ese HTML y la configuración JSON (ver config_from_json: title, width, height, min_width, min_height, x, y,
/// fullscreen, frameless, always_on_top, transparent, devtools, on_close, dir, icon, ctx, bridge_port). Bloquea hasta que se cierra.
/// `ctx` es el texto que el anfitrión recibe en sus manejadores (spkui_set_command_handler / spkui_set_route_handler).
/// html puede ser NULL o vacío si el anfitrión sirve "/" con su manejador de rutas. Códigos como spkui_run_html.
#[no_mangle]
pub unsafe extern "C" fn spkui_run_window(html: *const c_char, config_json: *const c_char) -> c_int {
    let html = opt_str(html).unwrap_or_default();
    let cfg: serde_json::Value = match opt_str(config_json) {
        Some(s) if !s.trim().is_empty() => match serde_json::from_str(&s) { Ok(v) => v, Err(e) => { eprintln!("[spkui] configuración JSON no válida: {e}"); return -2 } },
        _ => serde_json::json!({}),
    };
    #[cfg(target_os = "linux")]
    if cfg["linux_dmabuf_off"].as_bool().unwrap_or(false) && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    match catch_unwind(AssertUnwindSafe(|| crate::run_window(html, &cfg))) {
        Ok(Ok(())) => 0,
        Ok(Err(e)) => { eprintln!("[spkui] error al crear la ventana: {e}"); -4 }
        Err(_) => { set_eval(None); -5 }
    }
}

// ── Gancho del anfitrión ───────────────────────────────────────────────────────
// spkui es solo la ventana y el transporte. Lo que la página pide y el núcleo no conoce (sqlOpen, serialList, ping…) y las rutas HTTP
// que el servidor local no atiende, se ofrecen al anfitrión (spork.exe) por estos manejadores. Son síncronos: el manejador responde
// llamando a spkui_reply / spkui_reply_http dentro de la propia llamada y devuelve 1 (atendido) o 0 (no es suyo).

pub type CommandCb = unsafe extern "C" fn(user: *mut c_void, ctx: *const c_char, win: u64, cmd: *const c_char, args_json: *const c_char, reply: *mut c_void) -> c_int;
pub type RouteCb   = unsafe extern "C" fn(user: *mut c_void, ctx: *const c_char, win: u64, method: *const c_char, path: *const c_char, body: *const u8, body_len: usize, reply: *mut c_void) -> c_int;
pub type ClosedCb  = unsafe extern "C" fn(user: *mut c_void, ctx: *const c_char, win: u64);

static CMD_HANDLER:    Mutex<Option<(CommandCb, usize)>> = Mutex::new(None);
static ROUTE_HANDLER:  Mutex<Option<(RouteCb, usize)>>   = Mutex::new(None);
static CLOSED_HANDLER: Mutex<Option<(ClosedCb, usize)>>  = Mutex::new(None);

struct CmdReply { ok: bool, json: String }
pub(crate) struct HttpResp { pub status: u16, pub mime: String, pub body: Vec<u8> }

/// Registra (o quita, con NULL) el manejador de comandos del anfitrión.
#[no_mangle]
pub extern "C" fn spkui_set_command_handler(cb: Option<CommandCb>, user: *mut c_void) {
    if let Ok(mut g) = CMD_HANDLER.lock() { *g = cb.map(|f| (f, user as usize)); }
}
/// Registra (o quita) el manejador de rutas HTTP del anfitrión.
#[no_mangle]
pub extern "C" fn spkui_set_route_handler(cb: Option<RouteCb>, user: *mut c_void) {
    if let Ok(mut g) = ROUTE_HANDLER.lock() { *g = cb.map(|f| (f, user as usize)); }
}
/// Registra (o quita) el aviso de ventana cerrada, para que el anfitrión libere lo suyo.
#[no_mangle]
pub extern "C" fn spkui_set_closed_handler(cb: Option<ClosedCb>, user: *mut c_void) {
    if let Ok(mut g) = CLOSED_HANDLER.lock() { *g = cb.map(|f| (f, user as usize)); }
}

/// Respuesta de un comando: ok=1 con el resultado en JSON, ok=0 con el mensaje de error en `json_or_error`. Solo dentro del manejador.
#[no_mangle]
pub unsafe extern "C" fn spkui_reply(reply: *mut c_void, ok: c_int, json_or_error: *const c_char) {
    if reply.is_null() { return; }
    let r = &mut *(reply as *mut CmdReply);
    r.ok = ok != 0;
    r.json = opt_str(json_or_error).unwrap_or_default();
}
/// Respuesta de una ruta HTTP. Solo dentro del manejador; copia el cuerpo.
#[no_mangle]
pub unsafe extern "C" fn spkui_reply_http(reply: *mut c_void, status: c_int, mime: *const c_char, body: *const u8, body_len: usize) {
    if reply.is_null() { return; }
    let r = &mut *(reply as *mut HttpResp);
    r.status = status as u16;
    r.mime = opt_str(mime).unwrap_or_else(|| "application/octet-stream".into());
    r.body = if body.is_null() { Vec::new() } else { std::slice::from_raw_parts(body, body_len).to_vec() };
}

pub(crate) fn has_route_handler() -> bool { ROUTE_HANDLER.lock().map(|g| g.is_some()).unwrap_or(false) }

pub(crate) fn host_command(ctx: &str, win: u64, cmd: &str, args: &serde_json::Value) -> Option<Result<serde_json::Value, String>> {
    if let Some(r) = crate::api::run_command(cmd, args) { return Some(r); }   // comandos registrados desde Rust (spkui::command)
    let (cb, user) = CMD_HANDLER.lock().ok().and_then(|g| *g)?;
    let (c_ctx, c_cmd, c_args) = (CString::new(ctx).ok()?, CString::new(cmd).ok()?, CString::new(args.to_string()).ok()?);
    let mut r = CmdReply { ok: false, json: String::new() };
    let handled = catch_unwind(AssertUnwindSafe(|| unsafe {
        cb(user as *mut c_void, c_ctx.as_ptr(), win, c_cmd.as_ptr(), c_args.as_ptr(), &mut r as *mut CmdReply as *mut c_void)
    })).unwrap_or(0);
    if handled == 0 { return None; }
    Some(if r.ok { Ok(serde_json::from_str(&r.json).unwrap_or(serde_json::Value::Null)) } else { Err(r.json) })
}

pub(crate) fn host_route(ctx: &str, win: u64, method: &str, path: &str, body: &[u8]) -> Option<HttpResp> {
    let (cb, user) = ROUTE_HANDLER.lock().ok().and_then(|g| *g)?;
    let (c_ctx, c_m, c_p) = (CString::new(ctx).ok()?, CString::new(method).ok()?, CString::new(path).ok()?);
    let mut r = HttpResp { status: 200, mime: String::new(), body: Vec::new() };
    let handled = catch_unwind(AssertUnwindSafe(|| unsafe {
        cb(user as *mut c_void, c_ctx.as_ptr(), win, c_m.as_ptr(), c_p.as_ptr(), body.as_ptr(), body.len(), &mut r as *mut HttpResp as *mut c_void)
    })).unwrap_or(0);
    if handled == 0 { None } else { Some(r) }
}

pub(crate) fn host_closed(ctx: &str, win: u64) {
    let Some((cb, user)) = CLOSED_HANDLER.lock().ok().and_then(|g| *g) else { return };
    if let Ok(c) = CString::new(ctx) { let _ = catch_unwind(AssertUnwindSafe(|| unsafe { cb(user as *mut c_void, c.as_ptr(), win) })); }
}

// ── Varias ventanas en el mismo proceso ───────────────────────────────────────
// Cada spkui_open*/spkui_run_html* bloquea hasta que se cierra su ventana: para tener varias a la vez, llámalas desde hilos distintos
// (en Windows y Linux el bucle de eventos puede vivir en cualquier hilo; en macOS solo en el principal → una ventana).
// Cada ventana tiene un id (>0). spkui_eval/spkui_close sin id siguen apuntando a la de este hilo (dentro de un callback) o a la última abierta.

/// Id de la ventana de este hilo (dentro de un callback) o, si no, de la última abierta. 0 = ninguna.
#[no_mangle]
pub extern "C" fn spkui_current_window() -> u64 {
    let id = CUR.with(|c| c.get());
    if id != 0 { id } else { LAST.load(Ordering::SeqCst) }
}

/// Como spkui_eval pero a una ventana concreta. -1 si ya no existe.
#[no_mangle]
pub unsafe extern "C" fn spkui_eval_to(window: u64, js: *const c_char) -> c_int {
    match opt_str(js) { Some(js) => send_js_to(window, js), None => -2 }
}

/// Pide cerrar una ventana concreta.
#[no_mangle]
pub extern "C" fn spkui_close_window(window: u64) -> c_int {
    send_js_to(window, "window.ipc.postMessage(JSON.stringify({cmd:\"close\"}))".to_string())
}

/// Como spkui_set_message_callback pero el callback recibe el id de la ventana que emite. Pueden coexistir los dos.
#[no_mangle]
pub extern "C" fn spkui_set_message_callback_ex(cb: Option<MessageCbEx>, user: *mut c_void) {
    if let Ok(mut g) = CALLBACK_EX.lock() { *g = cb.map(|f| (f, user as usize)); }
}

/// Como spkui_run_html; escribe en *out_id el id de la ventana en cuanto se crea. out_id puede ser NULL.
#[no_mangle]
pub unsafe extern "C" fn spkui_run_html_win(
    html: *const c_char, title: *const c_char, width: u32, height: u32,
    base_dir: *const c_char, flags: u32, out_id: *mut u64,
) -> c_int {
    OUT_ID.with(|o| o.set(out_id as usize));
    let rc = spkui_run_html(html, title, width, height, base_dir, flags);
    OUT_ID.with(|o| o.set(0));
    rc
}

// ── Retrocompatibilidad: nombres antiguos (vspk_*) como alias de spkui_* ───────────
#[no_mangle] pub extern "C" fn vspk_version() -> *const c_char { spkui_version() }
#[no_mangle] pub extern "C" fn vspk_set_message_callback(cb: Option<MessageCb>, user: *mut c_void) { spkui_set_message_callback(cb, user) }
#[no_mangle] pub unsafe extern "C" fn vspk_eval(js: *const c_char) -> c_int { spkui_eval(js) }
#[no_mangle] pub extern "C" fn vspk_close() -> c_int { spkui_close() }
#[no_mangle] pub unsafe extern "C" fn vspk_run_html(html: *const c_char, title: *const c_char, width: u32, height: u32, base_dir: *const c_char, flags: u32) -> c_int { spkui_run_html(html, title, width, height, base_dir, flags) }
#[no_mangle] pub extern "C" fn vspk_current_window() -> u64 { spkui_current_window() }
#[no_mangle] pub unsafe extern "C" fn vspk_eval_to(window: u64, js: *const c_char) -> c_int { spkui_eval_to(window, js) }
#[no_mangle] pub extern "C" fn vspk_close_window(window: u64) -> c_int { spkui_close_window(window) }
#[no_mangle] pub extern "C" fn vspk_set_message_callback_ex(cb: Option<MessageCbEx>, user: *mut c_void) { spkui_set_message_callback_ex(cb, user) }
#[no_mangle] pub unsafe extern "C" fn vspk_run_html_win(html: *const c_char, title: *const c_char, width: u32, height: u32, base_dir: *const c_char, flags: u32, out_id: *mut u64) -> c_int { spkui_run_html_win(html, title, width, height, base_dir, flags, out_id) }
