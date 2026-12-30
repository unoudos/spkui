#![allow(dead_code, unused)]

// spkui — launcher de ventanas nativas para Spork
//
// Filosofía:
//   • spkui hace UNA cosa: mostrar HTML en una ventana nativa (wry/tao)
//   • bun sporkc.js compila el .spk/.htv a HTML via `--print-html`
//   • spkui sirve ese HTML localmente (sin CORS, archivos del disco accesibles)
//   • La API nativa (dialogs, clipboard, notify, watch) se inyecta via JS
//
// Compilador: bun sporkc.js (bun en PATH + sporkc.js junto a spkui o en SPORKC=ruta)
//
// Uso: es una librería (spkui.dll / libspkui.so / libspkui.dylib + crate rlib); no hay spkui.exe.
//   spkui_open(ruta) abre .htv / .spk / .wsk · spkui_run_html(html…) abre HTML propio · spkui_open_config(json) abre con configuración.
//   Quien lanza las apps por doble clic es spork.exe, que carga esta librería.

#[cfg_attr(any(target_os = "android", target_os = "ios"), path = "nativemenu_movil.rs")]
mod nativemenu;
#[cfg(any(target_os = "android", target_os = "ios"))]
#[path = "stubs_movil.rs"]
mod stubs;
#[cfg(any(target_os = "android", target_os = "ios"))]
use stubs::muda;
mod spkui_api;
mod proc;
mod spkui_ipc;
pub mod ffi;
pub mod api;
pub mod ui;
pub use api::{close, command, eval, json, on_message, run_html, Error, Options, Value};
mod fetchproxy;
mod winlook;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod movil;
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;

/// Construye la configuración de ventana a partir de un JSON ({title,width,height,min_width,min_height,x,y,fullscreen,frameless,
/// always_on_top,transparent,devtools,on_close,dir,icon,ctx,bridge_port}). Las rutas relativas de `icon` cuelgan de `dir`.
pub(crate) fn config_from_json(v: &Value) -> WinConfig {
    let mut cfg = WinConfig::default();
    if let Some(t) = v["title"].as_str()          { cfg.title         = t.into(); }
    if let Some(w) = v["width"].as_u64()          { cfg.width         = w as u32; }
    if let Some(h) = v["height"].as_u64()         { cfg.height        = h as u32; }
    if let Some(w) = v["min_width"].as_u64()      { cfg.min_width     = w as u32; }
    if let Some(h) = v["min_height"].as_u64()     { cfg.min_height    = h as u32; }
    if let Some(x) = v["x"].as_i64()              { cfg.x             = Some(x as i32); }
    if let Some(y) = v["y"].as_i64()              { cfg.y             = Some(y as i32); }
    if let Some(b) = v["fullscreen"].as_bool()    { cfg.fullscreen    = b; }
    if let Some(b) = v["frameless"].as_bool()     { cfg.frameless     = b; }
    if let Some(b) = v["always_on_top"].as_bool() { cfg.always_on_top = b; }
    if let Some(b) = v["transparent"].as_bool()   { cfg.transparent   = b; }
    if let Some(b) = v["devtools"].as_bool()      { cfg.devtools      = b; }
    if let Some(b) = v["win_look"].as_bool()      { cfg.win_look      = b; }
    if let Some(s) = v["on_close"].as_str()       { cfg.on_close      = s.into(); }
    if let Some(s) = v["dir"].as_str()            { cfg.spk_dir       = s.into(); }
    if let Some(s) = v["ctx"].as_str()            { cfg.host_ctx      = s.into(); }
    if let Some(p) = v["bridge_port"].as_u64()    { cfg.bridge_port   = Some(p as u16); }
    if let Some(s) = v["icon"].as_str()           { cfg.icon_path     = Some(cfg.spk_dir.join(s)); }
    cfg
}

/// Abre una ventana con ese HTML y la configuración JSON; bloquea hasta que se cierra.
pub(crate) fn run_window(html: String, v: &Value) -> Result<(), String> {
    launch_window(html, config_from_json(v)).map_err(|e| e.to_string())
}


use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::WebViewBuilder;
#[cfg(not(target_os = "ios"))]
use tao::platform::run_return::EventLoopExtRunReturn;
#[cfg(target_os = "ios")]
use ios::RunReturnIos;

/// Bucle de eventos que puede crearse fuera del hilo principal del proceso: la JVM (JNA) y otros hosts llaman a spkui_open/spkui_run_html
/// desde un hilo que no es el primero del proceso. En macOS sigue exigiendo el hilo principal (java -XstartOnFirstThread).
fn new_event_loop() -> tao::event_loop::EventLoop<()> {
    let mut b = EventLoopBuilder::<()>::with_user_event();
    #[cfg(target_os = "windows")]
    { use tao::platform::windows::EventLoopBuilderExtWindows; b.with_any_thread(true); }
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "ios"))))]
    { use tao::platform::unix::EventLoopBuilderExtUnix; b.with_any_thread(true); }
    b.build()
}

// Coloca la ventana según `pos` (IPC "snap"): left/right/top/bottom, esquinas, center, maximize, restore.
fn snap_window(window: &tao::window::Window, pos: &str) {
    use tao::dpi::{PhysicalPosition, PhysicalSize};
    let p = pos.to_ascii_lowercase().replace(['-', '_', ' '], "");
    match p.as_str() {
        "maximize" | "max" | "full" => { window.set_maximized(true); return; }
        "restore"                   => { window.set_maximized(false); window.set_fullscreen(None); return; }
        _ => {}
    }
    let Some(m) = window.current_monitor().or_else(|| window.primary_monitor()) else { return; };
    let (mp, ms) = (m.position(), m.size());
    let (mx, my, mw, mh) = (mp.x, mp.y, ms.width as i32, ms.height as i32);
    let (hw, hh) = (mw / 2, mh / 2);
    let (x, y, w, h) = match p.as_str() {
        "left"        => (mx,      my,      hw, mh),
        "right"       => (mx + hw, my,      hw, mh),
        "top"         => (mx,      my,      mw, hh),
        "bottom"      => (mx,      my + hh, mw, hh),
        "topleft"     => (mx,      my,      hw, hh),
        "topright"    => (mx + hw, my,      hw, hh),
        "bottomleft"  => (mx,      my + hh, hw, hh),
        "bottomright" => (mx + hw, my + hh, hw, hh),
        "center" => {
            let s = window.outer_size();
            window.set_maximized(false);
            window.set_outer_position(PhysicalPosition::new(mx + (mw - s.width as i32) / 2, my + (mh - s.height as i32) / 2));
            return;
        }
        _ => return,
    };
    window.set_maximized(false);
    window.set_outer_position(PhysicalPosition::new(x, y));
    window.set_inner_size(PhysicalSize::new(w.max(1) as u32, h.max(1) as u32));
}

// Aplica un comando de gestión de ventana recibido por IPC (move/resize/snap/focus).
fn apply_wm(window: &tao::window::Window, cmd: spkui_ipc::WmCmd) {
    use tao::dpi::{PhysicalPosition, PhysicalSize};
    match cmd {
        spkui_ipc::WmCmd::Focus => { window.set_minimized(false); window.set_focus(); }
        spkui_ipc::WmCmd::Move { x, y } => window.set_outer_position(PhysicalPosition::new(x, y)),
        spkui_ipc::WmCmd::Resize { w, h } => window.set_inner_size(PhysicalSize::new(w.max(1), h.max(1))),
        spkui_ipc::WmCmd::Snap(pos) => snap_window(window, &pos),
    }
}

fn sync_own_geometry(window: &tao::window::Window) {
    if let Ok(p) = window.outer_position() {
        let s = window.inner_size();
        spkui_ipc::update_own_geometry(p.x, p.y, s.width, s.height);
    }
}

// ── Crear el WebView según plataforma ───────────────────────
// En Linux (X11 y Wayland/WSLg) wry no puede usar el handle de tao: hay que montarlo
// sobre el contenedor GTK de la ventana (build_gtk). En Windows/macOS se usa build().
trait BuildAny {
    fn build_any(self, window: &tao::window::Window) -> wry::Result<wry::WebView>;
}
impl BuildAny for WebViewBuilder<'_> {
    #[cfg(target_os = "linux")]
    fn build_any(self, window: &tao::window::Window) -> wry::Result<wry::WebView> {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().expect("la ventana tao no tiene contenedor GTK");
        self.build_gtk(vbox)
    }
    #[cfg(not(target_os = "linux"))]
    fn build_any(self, window: &tao::window::Window) -> wry::Result<wry::WebView> {
        self.build(window)
    }
}
use std::sync::{Arc, Mutex};

// ── Configuración de ventana ──────────────────────────────────────────────────

#[derive(Debug)]
struct WinConfig {
    title:         String,
    width:         u32,
    height:        u32,
    min_width:     u32,
    min_height:    u32,
    x:             Option<i32>,
    y:             Option<i32>,
    fullscreen:    bool,
    frameless:     bool,
    always_on_top: bool,
    transparent:   bool,
    devtools:      bool,
    on_close:      String,
    spk_dir:       std::path::PathBuf,  // directorio del .htv/.spk — para servir assets
    icon_path:     Option<std::path::PathBuf>, // icono de ventana
    host_ctx:      String,              // identificador que el anfitrión (spork.exe…) recibe en sus callbacks de comandos y rutas
    win_look:      bool,                // Linux: aspecto tipo Windows (ver winlook.rs)
    bridge_port:   Option<u16>,         // puerto local al que se reenvían /cb/* y /events (backend del anfitrión)
    args:          Vec<String>,         // se entregan a la página como window.__spkui_args
}

impl Default for WinConfig {
    fn default() -> Self {
        WinConfig {
            title:         "spkui".into(),
            width:         1024,
            height:        768,
            min_width:     0,
            min_height:    0,
            x:             None,
            y:             None,
            fullscreen:    false,
            frameless:     false,
            always_on_top: false,
            transparent:   false,
            devtools:      false,
            on_close:      String::new(),
            spk_dir:       std::path::PathBuf::from("."),
            icon_path:     None,
            host_ctx:      String::new(),
            win_look:      false,
            bridge_port:   None,
            args:          Vec::new(),
        }
    }
}

// ── Encontrar spork.exe ──────────────────────────────────────────────────────

// ── Compilar .htv/.spk → HTML via spork.exe ───────────────────────────────────

// Leer # @windowW / # @windowH del HTML generado (están en comentarios o meta)
// ── Servidor local de assets ──────────────────────────────────────────────────
//
// Sirve archivos del directorio del .htv/.spk sin CORS.
// El WebView carga el HTML desde http://127.0.0.1:PORT/
// Las rutas relativas (<img src="foto.png">) resuelven contra ese servidor.

/// Servidor local con puerto ESTABLE por app. localStorage/IndexedDB del WebView dependen del origen (http://127.0.0.1:PUERTO):
/// con un puerto aleatorio en cada arranque, lo que la app guardaba (tipo de letra, tema, ajustes…) se perdía al cerrarla.
/// El puerto sale de un hash de la carpeta de la app (rango 20000-39999, fuera del rango efímero de Windows); si está ocupado
/// (p. ej. otra ventana de la misma app) prueba los siguientes y, como último recurso, uno aleatorio.
fn bind_estable(spk_dir: &std::path::Path) -> std::net::TcpListener {
    let mut h: u64 = 0xcbf29ce484222325;   // FNV-1a
    let seed = spk_dir.to_string_lossy().to_lowercase().replace('\\', "/");
    for b in seed.trim_end_matches('/').bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    for i in 0..8u64 {
        let port = 20000 + (h.wrapping_add(i * 7919) % 20000) as u16;
        if let Ok(l) = std::net::TcpListener::bind(("127.0.0.1", port)) { return l; }
    }
    std::net::TcpListener::bind("127.0.0.1:0").unwrap()
}

fn start_asset_server(spk_dir: std::path::PathBuf, html: Arc<Vec<u8>>, bridge_port: Option<u16>,
                      icon_path: Option<std::path::PathBuf>, fetch_token: String, host_ctx: String,
                      win_id: Arc<std::sync::atomic::AtomicU64>,
                      ipc: Arc<std::sync::OnceLock<spkui_api::IpcServerConfig>>) -> u16 {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = bind_estable(&spk_dir);
    let port = listener.local_addr().unwrap().port();

    // Token propio de /proxy (distinto del de la ventana): va escrito en el HTML principal, y el de la ventana
    // abre además /invoke y los comandos nativos.
    let proxy_token = fetchproxy::new_token();

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue; };
            let proxy_token = proxy_token.clone();
            let spk_dir   = spk_dir.clone();
            let html      = html.clone();
            let icon_path = icon_path.clone();
            let fetch_token = fetch_token.clone();
            let host_ctx = host_ctx.clone();
            let win_id = win_id.clone();
            let ipc = ipc.clone();

            std::thread::spawn(move || {
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf);

                // Extraer path completo con query string para el proxy
                let full_path = req.lines().next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();

                let path = full_path.split('?').next().unwrap_or("/");

                // POST /invoke → comandos nativos (__spkui.invoke). Mismo origen que la página, exige el token de la ventana.
                if path == "/invoke" {
                    match ipc.get() {
                        Some(cfg) => { if let Ok(s) = stream.try_clone() { spkui_api::handle_invoke(s, &buf[..n], cfg); } }
                        None => { let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n"); }
                    }
                    return;
                }

                // /cb/*, /events y las rutas del anfitrión llegan al programa de detrás: solo para la propia app
                let de_la_app = peticion_propia(&req, port);
                if bridge_port.is_some() && (path.starts_with("/cb/") || path == "/events") && !de_la_app {
                    let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                    return;
                }

                // GET /cb/* → proxy al servidor spkui_bridge del proceso Spork
                if let Some(bp) = bridge_port {
                    if path.starts_with("/cb/") {
                        let target = format!("http://127.0.0.1:{}{}", bp, path);
                        match proxy_fetch(&target) {
                            Ok((status, ct, body)) => {
                                let header = format!(
                                    "HTTP/1.1 {} {}\r\nContent-Type: {}\r\n\
                                     Content-Length: {}\r\n\r\n",
                                    status, status_reason(status), ct, body.len()
                                );
                                let _ = stream.write_all(header.as_bytes());
                                let _ = stream.write_all(&body);
                            }
                            Err(_) => {
                                let body = b"bridge unavailable";
                                let header = format!(
                                    "HTTP/1.1 502 Bad Gateway\r\nContent-Type: text/plain\r\n\
                                     Content-Length: {}\r\n\r\n",
                                    body.len()
                                );
                                let _ = stream.write_all(header.as_bytes());
                                let _ = stream.write_all(body);
                            }
                        }
                        return;
                    }

                    // GET /events → proxy SSE streaming al spkui_bridge
                    if path == "/events" {
                        if let Ok(mut upstream) = std::net::TcpStream::connect(
                            format!("127.0.0.1:{}", bp)
                        ) {
                            let req = "GET /events HTTP/1.1\r\nHost: localhost\r\n\
                                       Accept: text/event-stream\r\nCache-Control: no-cache\r\n\
                                       Connection: keep-alive\r\n\r\n";
                            let _ = upstream.write_all(req.as_bytes());
                            if let Ok(mut stream2) = stream.try_clone() {
                                let _ = std::io::copy(&mut upstream, &mut stream2);
                            }
                        }
                        return;
                    }
                }

                // /__spkui_fetch → fetch() de la página sin CORS (método, cabeceras y cuerpo; ver fetchproxy.rs)
                if path == "/__spkui_fetch" {
                    fetchproxy::handle(&mut stream, &buf[..n], &full_path, &fetch_token);
                    return;
                }

                // GET /proxy?t=<token>&url=https://... → proxy HTTP para spk://proxy/ en el HTML principal.
                // Sin token (o con otro Host: DNS rebinding) otra web podría usarlo para leer la red local.
                if path == "/proxy" {
                    let url = full_path.strip_prefix("/proxy?t=")
                        .and_then(|q| q.strip_prefix(proxy_token.as_str()))
                        .and_then(|q| q.strip_prefix("&url="));
                    let url = match url {
                        Some(u) if host_local(&req, port) => urlenc_decode(u),
                        _ => {
                            let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                            return;
                        }
                    };

                    if url.is_empty() {
                        let body = b"missing url";
                        let _ = stream.write_all(
                            format!("HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes()
                        );
                        let _ = stream.write_all(body);
                        return;
                    }

                    match proxy_fetch(&url) {
                        Ok((status, ct, body)) => {
                            let header = format!(
                                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\n\
                                 Content-Length: {}\r\n\r\n",
                                status, status_reason(status), ct, body.len()
                            );
                            let _ = stream.write_all(header.as_bytes());
                            let _ = stream.write_all(&body);
                        }
                        Err(e) => {
                            let body = format!("proxy error: {e}").into_bytes();
                            let header = format!(
                                "HTTP/1.1 502 Bad Gateway\r\nContent-Type: text/plain\r\n\
                                 Content-Length: {}\r\n\r\n",
                                body.len()
                            );
                            let _ = stream.write_all(header.as_bytes());
                            let _ = stream.write_all(&body);
                        }
                    }
                    return;
                }

                // GET /spork.css, /spork.js (también .min) y /ui.js → incrustados en el exe (los usa Spork Studio)
                if matches!(path, "/spork.css" | "/spork.min.css" | "/spork.js" | "/spork.min.js" | "/ui.js") {
                    let (ct, body): (&str, &str) = if path.ends_with(".css") {
                        ("text/css; charset=utf-8", include_str!("spork.min.css"))
                    } else if path == "/ui.js" {
                        // capa de widgets (spkui_ui.h, spkui.ui de Python…): renderer único, ya no hace falta junto al exe
                        ("application/javascript; charset=utf-8", include_str!("../c/ui/ui.js"))
                    } else {
                        ("application/javascript; charset=utf-8", include_str!("spork.min.js"))
                    };
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nCache-Control: no-store\r\n\
                         Access-Control-Allow-Origin: *\r\nContent-Length: {}\r\n\r\n",
                        ct, body.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(body.as_bytes());
                    return;
                }

                // Rutas del anfitrión (spork.exe…): cualquier petición que el núcleo no atiende se ofrece primero a su
                // manejador (spkui_set_route_handler). Incluye «/», para que pueda servir una página generada después de abrir.
                if ffi::has_route_handler() {
                    if !de_la_app {
                        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                        return;
                    }
                    let method = req.split_whitespace().next().unwrap_or("GET").to_string();
                    let body = if method == "POST" || method == "PUT" { read_request_body(&mut stream, &buf[..n]) } else { Vec::new() };
                    if let Some(r) = ffi::host_route(&host_ctx, win_id.load(std::sync::atomic::Ordering::SeqCst), &method, &full_path, &body) {
                        let reason = status_reason(r.status);
                        let header = format!(
                            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nCache-Control: no-store\r\nContent-Length: {}\r\n\r\n",
                            r.status, reason, r.mime, r.body.len());
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(&r.body);
                        return;
                    }
                }

                // GET / → HTML principal (reescribir spk://proxy/ → /proxy?t=<token>&url=)
                if path == "/" || path.is_empty() {
                    // lleva el token de /proxy: solo para este servidor y sin CORS (otra web no puede leerlo)
                    if !host_local(&req, port) {
                        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                        return;
                    }
                    let html_owned = String::from_utf8_lossy(&html).into_owned();
                    let html_patched = html_owned.replace("spk://proxy/", &format!("/proxy?t={proxy_token}&url="));
                    let bytes = html_patched.as_bytes();
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
                         Content-Length: {}\r\n\r\n",
                        bytes.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(bytes);
                    return;
                }


                // GET /archivo.png etc → servir desde spk_dir (con fallback a icon_path para favicon)
                let rel = path.trim_start_matches('/');
                // solo dentro de la carpeta de la app y solo para este servidor (Host: evita DNS rebinding)
                let safe = match ruta_segura(rel) {
                    Some(r) if host_local(&req, port) => r,
                    _ => {
                        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                        return;
                    }
                };
                let file_path_primary = spk_dir.join(&safe);

                // Fallback al icono configurado cuando el navegador pide /favicon.*
                // y el archivo no existe en spk_dir (p.ej. cuando spk_dir es un tmpdir).
                let is_favicon = safe == "favicon.ico" || safe == "favicon.png"
                              || safe == "icon.ico"    || safe == "icon.png";
                let file_path = if is_favicon && !file_path_primary.exists() {
                    icon_path.clone().unwrap_or(file_path_primary)
                } else {
                    file_path_primary
                };
                // Sin icono que servir: 204 sin ruido (antes salía un 404 y una línea "serving" en cada arranque)
                if is_favicon && !file_path.exists() {
                    let _ = stream.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n");
                    return;
                }
                eprintln!("[spkui] serving: {:?}", file_path);

                match std::fs::read(&file_path) {
                    Ok(bytes) => {
                        let mime = mime_for_ext(
                            file_path.extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                        );
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\n\
                             Content-Length: {}\r\n\r\n",
                            mime, bytes.len()
                        );
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(&bytes);
                    }
                    Err(_) => {
                        let body = b"not found";
                        let header = format!(
                            "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\n\
                             Content-Length: {}\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(body);
                    }
                }
            });
        }
    });

    port
}

/// Lee el cuerpo de una petición HTTP (Content-Length) a partir de lo que ya se leyó del socket. Tope: 512 MB.
pub(crate) fn read_request_body(stream: &mut std::net::TcpStream, head: &[u8]) -> Vec<u8> {
    use std::io::Read;
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let Some(hend) = head.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4) else { return Vec::new() };
    let hdr = String::from_utf8_lossy(&head[..hend]).to_ascii_lowercase();
    let len: usize = hdr.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    let len = len.min(512 * 1024 * 1024);
    let mut body: Vec<u8> = head[hend..].iter().copied().take_while(|_| true).collect();
    // `head` es el buffer entero de 8192 bytes: los bytes sin escribir son ceros, hay que cortar donde acaba la petición
    if body.len() > len { body.truncate(len); }
    let mut tmp = [0u8; 65536];
    while body.len() < len {
        match stream.read(&mut tmp) { Ok(0) | Err(_) => break, Ok(n) => body.extend_from_slice(&tmp[..n]) }
    }
    body
}

/// Ruta pedida → ruta relativa dentro de la carpeta de la app; None si intenta salir de ella.
/// Se mira componente a componente (con «/» y «\\»): nada de «..», unidades «C:» ni rutas absolutas o UNC.
fn ruta_segura(rel: &str) -> Option<String> {
    let mut partes = Vec::new();
    for p in rel.split(|c| c == '/' || c == '\\') {
        if p.is_empty() || p == "." { continue; }
        // Windows recorta puntos y espacios finales: «.. » o «...» no son nombres válidos
        if p.contains(':') || p.trim_end_matches(|c| c == '.' || c == ' ').is_empty() { return None; }
        partes.push(p);
    }
    // separador del sistema: con rutas \\?\C:\… Windows no acepta «/»
    Some(partes.join(std::path::MAIN_SEPARATOR_STR))
}

/// ¿La petición es de la propia app? Host de este servidor y, si el navegador los manda, `Origin` propio y
/// `Sec-Fetch-Site` same-origin/none. Quitar CORS no basta: otra web podría lanzar un POST aunque no lea la respuesta.
fn peticion_propia(req: &str, port: u16) -> bool {
    let cab = |nombre: &str| req.lines().skip(1).take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.eq_ignore_ascii_case(nombre))
        .map(|(_, v)| v.trim());
    host_local(req, port)
        && cab("origin").map_or(true, |o| o == format!("http://127.0.0.1:{port}") || o == format!("http://localhost:{port}"))
        && cab("sec-fetch-site").map_or(true, |s| s == "same-origin" || s == "none")
}

/// ¿La petición va dirigida a este servidor? (cabecera Host: 127.0.0.1:puerto o localhost:puerto)
fn host_local(req: &str, port: u16) -> bool {
    req.lines().skip(1).take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.eq_ignore_ascii_case("host"))
        .map_or(false, |(_, v)| v.trim() == format!("127.0.0.1:{port}") || v.trim() == format!("localhost:{port}"))
}

fn urlenc_decode(s: &str) -> String {
    // %XX son BYTES: se juntan y se interpretan como UTF-8 (antes cada byte pasaba a carácter suelto y rompía los no ASCII).
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz");
                match u8::from_str_radix(hex, 16) {
                    Ok(n) => { out.push(n); i += 3; }
                    Err(_) => { out.push(b'%'); i += 1; }
                }
            }
            b'+' => { out.push(b' '); i += 1; }
            c => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Proxy HTTP/HTTPS via reqwest — soporta TLS sin configuración extra.
fn proxy_fetch(url: &str) -> Result<(u16, String, Vec<u8>), String> {
    let resp = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .header("User-Agent", "spkui/1.0")
        .send()
        .map_err(|e| e.to_string())?;

    let status = resp.status().as_u16();
    let ct = resp.headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();

    let body = resp.bytes().map_err(|e| e.to_string())?.to_vec();
    Ok((status, ct, body))
}

fn status_reason(status: u16) -> &'static str {
    reqwest::StatusCode::from_u16(status).ok().and_then(|c| c.canonical_reason()).unwrap_or("OK")
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "html"|"htm"  => "text/html; charset=utf-8",
        "js"|"mjs"    => "text/javascript",
        "css"         => "text/css",
        "json"        => "application/json",
        "wasm"        => "application/wasm",
        "png"         => "image/png",
        "jpg"|"jpeg"  => "image/jpeg",
        "gif"         => "image/gif",
        "svg"         => "image/svg+xml",
        "ico"         => "image/x-icon",
        "webp"        => "image/webp",
        "mp3"         => "audio/mpeg",
        "ogg"         => "audio/ogg",
        "mp4"         => "video/mp4",
        "webm"        => "video/webm",
        "ttf"         => "font/ttf",
        "woff"        => "font/woff",
        "woff2"       => "font/woff2",
        "xml"         => "application/xml",
        "txt"         => "text/plain",
        _             => "application/octet-stream",
    }
}

// ── Script de inicialización — API nativa spkui ────────────────────────────────

fn make_init_script(ipc_port: u16, ws_port: u16, token: &str) -> String {
    let dialogs_js = include_str!("dialogs.js");
    let compat_js = include_str!("compat.js");
    format!(r#"
// ── Compatibilidad entre motores (WebView2 / WebKit) ─────────────────────────
{compat_js}
// ── Puerto del servidor HTTP IPC ─────────────────────────────────────────────
window.__spkui_ipc_port = {ipc_port};
window.__spkui_ws_port  = {ws_port};
window.__spkui_token    = "{token}";

// ── Dialogs — diferido hasta que el DOM esté listo ───────────────────────────
(function() {{
  function __initDialogs() {{
    {dialogs_js}
  }}
  if (document.head) {{
    __initDialogs();
  }} else {{
    document.addEventListener('DOMContentLoaded', __initDialogs);
  }}
}})();

// ── API nativa spkui ──────────────────────────────────────────────────────────
//
// __spkui.invoke(cmd, args?) → Promise<result>
//
//   IPC bidireccional real: POST /invoke (mismo origen, cabecera X-Spkui-Token)
//   La respuesta llega directamente en el await — sin postMessage de vuelta,
//   sin eval_tx, sin event loop intermedio.
//
//   Comandos: setTitle, close, dialog, notify, wifiScan, ping, clipboardRead, clipboardWrite,
//             watch, watchStop, fetch, env, readFile, writeFile, readJSON, writeJSON, exists, readDir,
//             toggleFullscreen, openDevtools, confirmClose, cancelClose, emit

window.__spkui = {{

    // ── Núcleo IPC — fetch() real al servidor HTTP local ─────────────────────
    invoke: function(cmd, args) {{
        return fetch(
            '/invoke',
            {{
                method:  'POST',
                headers: {{ 'Content-Type': 'application/json', 'X-Spkui-Token': window.__spkui_token }},
                body:    JSON.stringify(Object.assign({{ cmd: cmd }}, args || {{}}))
            }}
        ).then(function(r) {{
            return r.json();
        }}).then(function(d) {{
            if (d.ok === false) {{ throw new Error(d.error || 'IPC error'); }}
            return d.result !== undefined ? d.result : d;
        }});
    }},

    // ── Aliases de conveniencia ───────────────────────────────────────────────
    setTitle:     function(t)            {{ return __spkui.invoke('setTitle',      {{ value: t }}); }},
    close:        function()             {{ window.ipc.postMessage('{{"cmd":"close"}}'); }},
    notify:       function(title, body)  {{ return __spkui.invoke('notify',        {{ title: title, body: body }}); }},
    wifiScan:     function()             {{ return __spkui.invoke('wifiScan'); }},
    ping:         function(host, timeout) {{ return __spkui.invoke('ping', {{ host: host, timeout: timeout || 2000 }}); }},
    confirmClose: function()             {{ window.ipc.postMessage('{{"cmd":"confirmClose"}}'); }},
    cancelClose:  function()             {{ window.ipc.postMessage('{{"cmd":"cancelClose"}}'); }},

    clipboard: {{
        write: function(text) {{ return __spkui.invoke('clipboardWrite', {{ text: text }}); }},
        read:  function()     {{ return __spkui.invoke('clipboardRead'); }},
    }},

    // fetch nativo sin restricciones CORS
    // opts: {{ method, headers, body, timeout, redirect }}
    fetch: function(url, opts) {{
        opts = opts || {{}};
        var args = {{
            url:      url,
            method:   opts.method   || 'GET',
            headers:  opts.headers  || {{}},
            timeout:  opts.timeout  || 15,
            redirect: opts.redirect || 'follow',
        }};
        if (opts.body != null) {{
            args.body = typeof opts.body === 'string' ? opts.body : JSON.stringify(opts.body);
        }}
        return __spkui.invoke('fetch', args);
    }},

    dialog:    function(opts)                {{ return __spkui.invoke('dialog',    opts); }},
    watchStop: function(id)                  {{ return __spkui.invoke('watchStop', {{ watchId: id }}); }},
    env:       function(key)                 {{ return __spkui.invoke('env',       key ? {{ key: key }} : {{}}); }},
    readFile:  function(path, enc)           {{ return __spkui.invoke('readFile',  {{ path: path, encoding: enc || 'utf8' }}); }},
    writeFile: function(path, data, enc)     {{ return __spkui.invoke('writeFile', {{ path: path, data: data, encoding: enc || 'utf8' }}); }},
    writeJSON: function(path, obj, pretty)   {{ return __spkui.invoke('writeFile', {{ path: path, data: JSON.stringify(obj, null, pretty ? 2 : 0), encoding: 'utf8' }}); }},
    readJSON:  function(path)                {{ return __spkui.invoke('readFile',  {{ path: path, encoding: 'utf8' }}).then(function (t) {{ return JSON.parse(t); }}); }},
    exists:    function(path)                {{ return __spkui.invoke('exists',    {{ path: path }}); }},
    readDir:   function(path)                {{ return __spkui.invoke('readDir',   {{ path: path }}); }},
    emit:      function(event, payload)      {{ return __spkui.invoke('emit',      {{ event: event, payload: payload }}); }},

    // watch: push desde Rust — sigue usando postMessage porque es un evento async
    // que Rust emite cuando el archivo cambia, no una respuesta a una petición.
    watch: function(path, cb) {{
        var id = ++window.__spkui._cbId;
        window.__spkui._cbs[id] = cb;
        __spkui.invoke('watch', {{ path: path, __cb: id }});
        return id;
    }},

    _cbId: 0,
    _cbs:  {{}}
}};

// ── Eventos push de Rust → JS (watch, on_close:confirm) ──────────────────────
// Solo se usa para eventos que Rust inicia (no respuestas a peticiones).
window.addEventListener('message', function(e) {{
    var d = e.data;

    // Notificación de cambio de archivo (watch)
    if (d && d.__spkui_reply != null) {{
        var cb = window.__spkui._cbs[d.__spkui_reply];
        if (cb) {{
            if (!d.__watch_keep) delete window.__spkui._cbs[d.__spkui_reply];
            cb(d.result);
        }}
    }}

    // on_close: confirm — Rust pide permiso para cerrar
    if (d && d.__spkui_wm === 'closeRequested') {{
        window.dispatchEvent(new CustomEvent('spkui:closeRequested'));
    }}
}});

// ── WebSocket — canal bidireccional con procesos externos ────────────────────
// window.__spkui_ws_port contiene el puerto del servidor WS de spkui.
// __spkui.ws() devuelve una Promise<WebSocket> ya conectado.
// Uso:
//   const ws = await __spkui.ws();
//   ws.send(JSON.stringify({{ cmd: 'eval', js: 'alert("hola")' }}));
//   ws.onmessage = e => console.log(JSON.parse(e.data));
(function() {{
    var _ws = null;
    var _pending = [];

    window.__spkui.ws = function() {{
        return new Promise(function(resolve, reject) {{
            if (_ws && _ws.readyState === 1) {{ resolve(_ws); return; }}
            if (_ws && _ws.readyState === 0) {{
                _pending.push({{ resolve: resolve, reject: reject }});
                return;
            }}
            _ws = new WebSocket('ws://127.0.0.1:' + window.__spkui_ws_port + '/?t=' + window.__spkui_token);
            _pending.push({{ resolve: resolve, reject: reject }});
            _ws.onopen  = function() {{
                _pending.forEach(function(p) {{ p.resolve(_ws); }});
                _pending = [];
            }};
            _ws.onerror = function(e) {{
                _pending.forEach(function(p) {{ p.reject(e); }});
                _pending = [];
                _ws = null;
            }};
            _ws.onclose = function() {{ _ws = null; }};
        }});
    }};

    // Shorthand: __spkui.wsSend(msg) — conecta si no está conectado
    window.__spkui.wsSend = function(msg) {{
        return window.__spkui.ws().then(function(ws) {{
            ws.send(typeof msg === 'string' ? msg : JSON.stringify(msg));
        }});
    }};
}})();

// ── F11 / F12 — fire-and-forget al ipc_handler de wry ────────────────────────
document.addEventListener('keydown', function(e) {{
    if (e.key === 'F11') {{
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({{ cmd: 'toggleFullscreen' }}));
    }}
    if (e.key === 'F12') {{
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({{ cmd: 'openDevtools' }}));
    }}
}});
"#, ipc_port = ipc_port, ws_port = ws_port, token = token, dialogs_js = dialogs_js, compat_js = compat_js)
}

// ── Lanzar ventana ────────────────────────────────────────────────────────────


// ── Icono de ventana ──────────────────────────────────────────────────────────

fn load_icon(path: &std::path::Path) -> Option<tao::window::Icon> {
    let bytes = std::fs::read(path).ok()?;
    icon_from_bytes(&bytes)
}

/// Icono ⚡ de spkui (icons/spkui.ico, incrustado en la librería): ventana de las apps que no traen icono propio.
#[cfg(any(windows, target_os = "linux"))]
fn default_icon() -> Option<tao::window::Icon> {
    icon_from_bytes(include_bytes!("../icons/spkui.ico"))
}
#[cfg(not(any(windows, target_os = "linux")))]
fn default_icon() -> Option<tao::window::Icon> { None }

fn icon_from_bytes(bytes: &[u8]) -> Option<tao::window::Icon> {
    // Si es .ico, extraer la imagen más grande embebida (igual que emitter_gui_rs)
    let payload: &[u8] = if bytes.len() > 6
        && bytes[0] == 0 && bytes[1] == 0
        && bytes[2] == 1 && bytes[3] == 0
    {
        let n = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let mut best_off = 0usize;
        let mut best_sz  = 0usize;
        for i in 0..n {
            let b = 6 + i * 16;
            if b + 16 > bytes.len() { break; }
            let sz  = u32::from_le_bytes(bytes[b+8..b+12].try_into().unwrap_or([0;4])) as usize;
            let off = u32::from_le_bytes(bytes[b+12..b+16].try_into().unwrap_or([0;4])) as usize;
            if sz > best_sz && off + sz <= bytes.len() { best_sz = sz; best_off = off; }
        }
        if best_sz > 0 { &bytes[best_off..best_off + best_sz] } else { bytes }
    } else {
        bytes
    };
    let img = image::load_from_memory(payload)
        .or_else(|_| image::load_from_memory(bytes))
        .ok()?
        .into_rgba8();
    let (w, h) = img.dimensions();
    tao::window::Icon::from_rgba(img.into_raw(), w, h).ok()
}




fn launch_window(html: String, mut cfg: WinConfig) -> wry::Result<()> {
    // --devtools desde línea de comandos sobrescribe el frontmatter
    if std::env::args().any(|a| a == "--devtools") { cfg.devtools = true; }

    let bridge_port = cfg.bridge_port;
    let host_ctx = cfg.host_ctx.clone();
    let win_id_cell = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let ipc_cell: Arc<std::sync::OnceLock<spkui_api::IpcServerConfig>> = Arc::new(std::sync::OnceLock::new());
    let html_bytes = Arc::new(html.into_bytes());
    let fetch_token = fetchproxy::new_token();
    let port = start_asset_server(cfg.spk_dir.clone(), html_bytes, bridge_port, cfg.icon_path.clone(), fetch_token.clone(), host_ctx.clone(), win_id_cell.clone(), ipc_cell.clone());

    let mut event_loop = new_event_loop();

    let win_look = winlook::enabled(cfg.win_look);
    #[cfg(target_os = "linux")]
    if win_look { winlook::gtk_settings(); }

    let mut wb = WindowBuilder::new()
        .with_title(&cfg.title)
        .with_inner_size(LogicalSize::new(cfg.width, cfg.height))
        .with_decorations(!cfg.frameless && !win_look)
        .with_always_on_top(cfg.always_on_top)
        .with_transparent(cfg.transparent);

    let win_icon = cfg.icon_path.as_ref().and_then(|p| load_icon(p)).or_else(default_icon);   // sin icono propio → el ⚡ de spkui
    if let Some(icon) = win_icon {
        // Windows: el botón de la barra de tareas usa el icono "grande"; sin esto sale el del .exe (el ⚡ de spk)
        #[cfg(windows)]
        { use tao::platform::windows::WindowBuilderExtWindows; wb = wb.with_taskbar_icon(Some(icon.clone())); }
        wb = wb.with_window_icon(Some(icon));
    }

    if cfg.min_width > 0 || cfg.min_height > 0 {
        wb = wb.with_min_inner_size(LogicalSize::new(cfg.min_width, cfg.min_height));
    }
    if let (Some(x), Some(y)) = (cfg.x, cfg.y) {
        wb = wb.with_position(tao::dpi::LogicalPosition::new(x, y));
    }
    if cfg.fullscreen {
        wb = wb.with_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
    }

    // iOS: como Tauri, ventana y WebView se crean cuando la app ya ha arrancado, a pantalla completa
    #[cfg(not(target_os = "ios"))]
    let ventana_hueco = Some(wb.build(&event_loop).unwrap());
    #[cfg(target_os = "ios")]
    let (mut ventana_hueco, mut ventana_pendiente) = {
        wb.window.inner_size = None;
        (None::<tao::window::Window>, Some(wb))
    };

    let on_close        = cfg.on_close.clone();
    let should_close    = Arc::new(Mutex::new(false));
    let sc_ipc          = should_close.clone();
    let is_fullscreen   = Arc::new(Mutex::new(cfg.fullscreen));
    let is_fs_ipc       = is_fullscreen.clone();
    // Canal de señales de cierre — capacidad 1, try_send no bloquea
    let (close_tx, close_rx) = std::sync::mpsc::sync_channel::<spkui_api::CloseSignal>(1);
    let close_tx_ipc    = close_tx.clone();
    let (eval_tx, eval_rx) = std::sync::mpsc::channel::<String>();
    ffi::set_eval(Some(eval_tx.clone()));   // spkui_eval() desde la API C
    let win_id = ffi::spkui_current_window();
    win_id_cell.store(win_id, std::sync::atomic::Ordering::SeqCst);
    // Menú nativo (muda): la página manda el árbol de menús por IPC y el bucle de eventos lo construye
    // (los menús de muda no son Send: tienen que crearse en el hilo del bucle).
    let (menu_tx, menu_rx) = std::sync::mpsc::channel::<Value>();
    let menu_tx_ipc   = menu_tx.clone();
    let proxy         = event_loop.create_proxy();
    let proxy_ipc     = proxy.clone();
    ffi::set_waker(win_id, Some(proxy.clone()));   // spkui_eval() despierta el bucle al instante
    let eval_tx_ipc   = eval_tx.clone();
    let (wl_tx, wl_rx) = std::sync::mpsc::channel::<String>();   // órdenes de la barra de título (winlook)
    let proxy_wl      = proxy.clone();

    let watchers: Arc<Mutex<std::collections::HashMap<u64, notify::RecommendedWatcher>>>
        = Arc::new(Mutex::new(std::collections::HashMap::new()));

    // ── Servidor IPC — canal genérico para cualquier lenguaje ─────────────────
    // Arranca el socket /tmp/spkui.sock (Unix) o \\.\pipe\spkui (Windows).
    // Cualquier proceso externo (Python, Ruby, YaBasic, etc.) puede:
    //   - Mandar comandos a la ventana (send, broadcast, move, resize...)
    //   - Recibir eventos emitidos desde el JS via cmd:"emit"
    let ipc_registry = spkui_ipc::new_registry();
    let ipc_channels = spkui_ipc::new_notify_channels();
    let ipc_channels_emit = ipc_channels.clone();
    spkui_ipc::start_server(ipc_registry, ipc_channels, eval_tx.clone());

    // Gestión de ventana por IPC: esta ventana se registra (id = PID) y el bucle aplica move/resize/snap/focus.
    let (wm_tx, wm_rx) = std::sync::mpsc::channel::<spkui_ipc::WmCmd>();
    #[cfg(not(target_os = "ios"))]
    {
        let window = ventana_hueco.as_ref().unwrap();
        let (px, py) = window.outer_position().map(|p| (p.x, p.y)).unwrap_or((0, 0));
        let sz = window.inner_size();
        let file = std::env::args().skip(1).find(|a| !a.starts_with("--")).unwrap_or_default();
        spkui_ipc::register_own(
            spkui_ipc::WindowInfo { id: std::process::id(), title: cfg.title.clone(), x: px, y: py, w: sz.width, h: sz.height, file },
            wm_tx,
        );
    }

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default();

    // ── Servidor HTTP IPC — canal bidireccional real JS ↔ Rust ──────────────
    // Puerto aleatorio en 127.0.0.1 — se inyecta en el JS como __spkui_ipc_port.
    // Comandos de ventana van por eval_tx; todo lo demás resuelve aquí directamente.
    // ── Servidor WebSocket bidireccional ──────────────────────────────────
    // Puerto aleatorio — inyectado en JS como window.__spkui_ws_port.
    // Clientes externos (Python, Go, C) se conectan aquí en lugar del socket.
    let ws_clients   = spkui_api::new_ws_clients();
    let ws_port      = spkui_api::start_ws_server(
        fetch_token.clone(),
        eval_tx.clone(),
        ws_clients.clone(),
        ipc_channels_emit.clone(),
    );

    let ipc_http_cfg = spkui_api::IpcServerConfig {
        eval_tx:         eval_tx.clone(),
        exe_dir:         exe_dir.clone(),
        watchers:        watchers.clone(),
        close_tx:        close_tx.clone(),
        ipc_emit:        ipc_channels_emit.clone(),
        should_close:    should_close.clone(),
        is_fullscreen:   is_fullscreen.clone(),
        devtools_enabled: cfg.devtools,
        ws_clients:      ws_clients.clone(),
        proc:            Arc::new(proc::ProcBridge::new(cfg.spk_dir.clone(), eval_tx.clone())),   // proc("x.exe") nativo, sin Bun
        token:           fetch_token.clone(),
        host_ctx:        host_ctx.clone(),
        win_id,
    };
    let _ = ipc_cell.set(ipc_http_cfg);   // el servidor de assets ya atiende /invoke

    let init_script = make_init_script(port, ws_port, &fetch_token);
    // Avisa a la página de que este spkui sabe poner el menú nativo (ver nativemenu.rs)
    // SPKUI_NO_NATIVE_MENU=1 desactiva el menú nativo (la página usa su barra HTML de siempre)
    let init_script = if win_look || std::env::var("SPKUI_NO_NATIVE_MENU").is_ok() {
        init_script
    } else {
        format!("{init_script}\nwindow.__spkui_native_menu_ok = true;\n")
    };
    // Argumentos que la página recibe en window.__spkui_args (los pone quien carga la librería: Options::args)
    let init_script = if cfg.args.is_empty() { init_script } else {
        format!("{init_script}\nwindow.__spkui_args={};\n", serde_json::to_string(&cfg.args).unwrap_or_else(|_| "[]".into()).replace("<", "\\u003c"))
    };
    // spkui_emit(nombre, datos): la página avisa al programa que carga la librería (spkui_set_message_callback)
    let init_script = format!("{init_script}\nwindow.spkui_emit=function(n,d){{window.ipc.postMessage(JSON.stringify({{cmd:'host',name:String(n),data:(typeof d==='string')?d:JSON.stringify(d)}}));}};window.vspk_emit=window.spkui_emit;\n");
    // fetch() sin CORS: las peticiones a otros orígenes salen por el servidor local (ver fetchproxy.rs)
    let init_script = format!("{init_script}\n{}\n",
        fetchproxy::SHIM_JS.replace("__PORT__", &port.to_string()).replace("__TOKEN__", &fetch_token));
    let init_script = if !win_look { init_script } else {
        format!("{init_script}\n{}\n", winlook::script(!cfg.frameless))
    };
    // Directorio de datos de WebView2 — AppData\Local\spkui\WebView2
    // Evita que wry cree "spkui.exe.WebView2" junto al ejecutable.
    let _wv2_dir = std::env::var("LOCALAPPDATA")
        .ok()
        .map(|p| std::path::PathBuf::from(p).join("spkui").join("WebView2"));
    // Sin CORS: lo resuelve el proxy local de fetch (fetchproxy.rs, /__spkui_fetch), no una bandera de Chromium (--disable-web-security está obsoleto).
    // Solo se desactiva el tracking prevention, que borra el almacenamiento (localStorage) del origen http://127.0.0.1:PUERTO.
    // WebView2 lee WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS al crear el environment.
    #[cfg(target_os = "windows")]
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--disable-features=msEdgeTrackingPrevention");
    let mut web_ctx = wry::WebContext::new(_wv2_dir);

    let devtools_enabled = cfg.devtools;

    #[cfg(target_os = "ios")]
    let web_ctx: &'static mut wry::WebContext = Box::leak(Box::new(web_ctx));
    #[cfg(not(target_os = "ios"))]
    let web_ctx = &mut web_ctx;
    let builder = WebViewBuilder::new_with_web_context(web_ctx)
        .with_devtools(cfg.devtools)
        .with_initialization_script(&init_script)
        .with_ipc_handler(move |msg| {
            // El IPC HTTP server maneja todo invoke() bidireccional.
            // Este handler solo recibe comandos de ventana fire-and-forget
            // (F11, F12, on_close confirm/cancel) — sin respuesta al JS.
            let Ok(v) = serde_json::from_str::<Value>(msg.body()) else { return; };
            match v["cmd"].as_str().unwrap_or("") {
                "host" => {
                    ffi::host_message(v["name"].as_str().unwrap_or(""), v["data"].as_str().unwrap_or(""));
                }
                "close" => {
                    *sc_ipc.lock().unwrap() = true;
                }
                c if win_look && c.starts_with("wl:") => {
                    let _ = wl_tx.send(c.to_string());
                    let _ = proxy_wl.send_event(());
                }
                "setMenu" => {
                    let _ = menu_tx_ipc.send(v["menu"].clone());
                    let _ = proxy_ipc.send_event(());   // despierta el bucle de eventos
                }
                "confirmClose" => {
                    let _ = close_tx_ipc.try_send(spkui_api::CloseSignal::Confirm);
                }
                "cancelClose" => {
                    let _ = close_tx_ipc.try_send(spkui_api::CloseSignal::Cancel);
                }
                "toggleFullscreen" => {
                    let mut fs = is_fs_ipc.lock().unwrap();
                    *fs = !*fs;
                    let _ = eval_tx_ipc.send(format!("window.__spkui_fs_req = {};", *fs));
                }
                "openDevtools" => {
                    if devtools_enabled {
                        let _ = eval_tx_ipc.send("window.__spkui_devtools_req = true;".into());
                    }
                }
                _ => {}
            }
        })
        .with_permission_handler(|kind| {
            use wry::{PermissionKind, PermissionResponse};
            match kind {
                PermissionKind::Camera | PermissionKind::Microphone => PermissionResponse::Allow,
                _ => PermissionResponse::Default,
            }
        })
        .with_url(&format!("http://127.0.0.1:{}/", port));
    // Rutas de los archivos soltados (solo Windows, opcional con SPKUI_DROP_PATHS=1): wry recibe el arrastre nativo y la
    // página recibe `__spkuiDrop(rutas, x, y)`. Con esto activado, la página ya no recibe el `drop` HTML5 de archivos.
    #[cfg(windows)]
    let builder = if std::env::var_os("SPKUI_DROP_PATHS").is_some() {
        let eval_tx_drop = eval_tx.clone();
        builder.with_drag_drop_handler(move |ev| {
            if let wry::DragDropEvent::Drop { paths, position: (x, y) } = ev {
                let list: Vec<String> = paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
                let list = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
                // la posición llega en píxeles físicos
                let _ = eval_tx_drop.send(format!("window.__spkuiDrop&&window.__spkuiDrop({list},{x}/(devicePixelRatio||1),{y}/(devicePixelRatio||1))"));
            }
            true
        })
    } else {
        builder
    };
    // iOS: como Tauri, el WebView se crea cuando la app ya ha arrancado
    #[cfg(not(target_os = "ios"))]
    let webview_hueco = Some(builder.build_any(ventana_hueco.as_ref().unwrap())?);
    #[cfg(target_os = "ios")]
    let (mut webview_hueco, mut pendiente) = (None::<wry::WebView>, Some(builder));

    // Clic en un elemento del menú nativo → la página ejecuta el callback del botón original
    {
        let eval_tx_menu = Mutex::new(eval_tx.clone());
        let proxy_menu   = Mutex::new(proxy.clone());
        muda::MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: muda::MenuEvent| {
            let id = serde_json::to_string(&e.id.0).unwrap_or_default();
            let _ = eval_tx_menu.lock().unwrap().send(format!("window.__spkui_menu_click&&window.__spkui_menu_click({id})"));
            let _ = proxy_menu.lock().unwrap().send_event(());
        })));
    }
    let mut native_menu: Option<muda::Menu> = None;

    let _exit_code = event_loop.run_return(move |event, _destino, control_flow| {
        #[cfg(target_os = "ios")]
        if let Event::NewEvents(tao::event::StartCause::Init) = &event {
            if let (Some(wb), Some(b)) = (ventana_pendiente.take(), pendiente.take()) {
                match wb.build(_destino) {
                    Ok(v) => {
                        match b.build_any(&v) {
                            Ok(w) => webview_hueco = Some(w),
                            Err(e) => eprintln!("[spkui] iOS: no se pudo crear el WebView: {e}"),
                        }
                        ventana_hueco = Some(v);
                    }
                    Err(e) => eprintln!("[spkui] iOS: no se pudo crear la ventana: {e}"),
                }
            }
        }
        let (Some(window), Some(webview)) = (ventana_hueco.as_ref(), webview_hueco.as_ref()) else { return };
        *control_flow = ControlFlow::WaitUntil(std::time::Instant::now() + std::time::Duration::from_millis(20));

        let _ = &native_menu;

        // ── Menú nativo pedido por la página ──────────────────────────────
        while let Ok(spec) = menu_rx.try_recv() {
            eprintln!("[spkui] menú nativo: la página envió {} menús", spec.as_array().map(|a| a.len()).unwrap_or(0));
            if let Some(m) = nativemenu::build(&spec) {
                if nativemenu::attach(&m, &window) {
                    eprintln!("[spkui] menú nativo: enganchado a la ventana");
                    native_menu = Some(m);   // el menú debe seguir vivo mientras exista la ventana
                    let _ = webview.evaluate_script("window.__spkui_menu_ok&&window.__spkui_menu_ok()");
                } else {
                    eprintln!("[spkui] menú nativo: no se pudo enganchar (se queda la barra HTML)");
                }
            }
        }

        // ── Despachar JS pendiente hacia el WebView ───────────────────────
        while let Ok(js) = eval_rx.try_recv() {
            if js.contains("__spkui_fs_req") {
                let fs = *is_fullscreen.lock().unwrap();
                if fs {
                    window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                } else {
                    window.set_fullscreen(None);
                }
            } else if js.contains("__spkui_devtools_req") {
                webview.open_devtools();
            } else if let Some(rest) = js.strip_prefix("document.title = ") {
                // __spkui.setTitle(): además de document.title, cambia el título real de la ventana.
                let lit = rest.trim_end().trim_end_matches(';');
                if let Ok(t) = serde_json::from_str::<String>(lit) {
                    window.set_title(&t);
                }
                let _ = webview.evaluate_script(&js);
            } else {
                let _ = webview.evaluate_script(&js);
            }
        }

        // ── Barra de título tipo Windows (Linux) ──────────────────────────
        while let Ok(cmd) = wl_rx.try_recv() {
            #[cfg(target_os = "linux")]
            winlook::command(&window, &cmd);
            #[cfg(not(target_os = "linux"))]
            let _ = cmd;
        }
        if win_look {
            if let Event::WindowEvent { event: WindowEvent::Resized(_), .. } = &event {
                let _ = webview.evaluate_script(&format!(
                    "window.__spkui_wl_state&&window.__spkui_wl_state({},{})",
                    window.is_maximized(), window.fullscreen().is_some()));
            }
        }

        // ── Gestión de ventana pedida por IPC (move/resize/snap/focus) ────
        let mut wm_changed = false;
        while let Ok(cmd) = wm_rx.try_recv() {
            apply_wm(&window, cmd);
            wm_changed = true;
        }
        if wm_changed { sync_own_geometry(&window); }
        if let Event::WindowEvent { event: WindowEvent::Moved(_) | WindowEvent::Resized(_), .. } = &event {
            sync_own_geometry(&window);
        }
        if let Event::LoopDestroyed = &event { spkui_ipc::unregister_own(); }

        // ── Cierre por __spkui.close() desde JS ───────────────────────────
        if *should_close.lock().unwrap() {
            *control_flow = ControlFlow::Exit;
            return;
        }

        // ── Señal de cierre desde close_rx (confirmClose / cancelClose) ──
        if let Ok(signal) = close_rx.try_recv() {
            if let spkui_api::CloseSignal::Confirm = signal {
                *control_flow = ControlFlow::Exit;
                return;
            }
            // Cancel: no hacer nada — la ventana sigue abierta
        }

        // ── Botón X de la ventana ─────────────────────────────────────────
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            match on_close.trim() {
                "hide" => {
                    window.set_visible(false);
                }
                "minimize" => {
                    window.set_minimized(true);
                }
                // El JS recibe spkui:closeRequested y llama confirmClose/cancelClose
                "confirm" => {
                    let _ = eval_tx.send(
                        "window.postMessage({__spkui_wm:'closeRequested'},'*')".to_string()
                    );
                }
                cmd if cmd.starts_with("exec:") => {
                    let shell_cmd = cmd.trim_start_matches("exec:").trim().to_string();
                    if !shell_cmd.is_empty() {
                        #[cfg(windows)]
                        let _ = std::process::Command::new("cmd")
                            .args(["/C", &shell_cmd])
                            .spawn();
                        #[cfg(not(windows))]
                        let _ = std::process::Command::new("sh")
                            .args(["-c", &shell_cmd])
                            .spawn();
                    }
                    *control_flow = ControlFlow::Exit;
                }
                _ => {
                    *control_flow = ControlFlow::Exit;
                }
            }
        }
    });
    // El anfitrión libera lo suyo (puertos serie abiertos, bases de datos…) de esta ventana.
    ffi::host_closed(&host_ctx, win_id);
    // Como librería la ventana debe devolver el control a quien la llamó (run() nunca vuelve).
    ffi::set_waker(win_id, None);
    ffi::set_eval(None);
    Ok(())
}

// ── HTX terminal web ──────────────────────────────────────────────────────────





// ── WSK — paquete ZIP distribuible (.wsk) ────────────────────────────────────
//
// Estructura del .wsk (ZIP):
//   app.htv / app.htx   → entry point
//   *.wasm              → módulos WASM
//   assets/             → imágenes, audio, datos
//   icon.ico / icon.png → icono de la app
//
// El frontmatter del .htv/.htx hace de manifest (title, width, height, icon...).
