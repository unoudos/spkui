// webcompile.rs — el compilador de Spork DENTRO del WebView (igual que spkui Android): sin spork.exe ni Bun.
//
// Flujo: la ventana abre una página «bootstrap» que carga sporkc.core.js (src-web/core, sin Bun) y compila el .htv/.htx/.spk
// leyendo los archivos por /__fs/…; luego hace POST del HTML a /__compiled y recarga «/», que ya sirve la página compilada.
// SPKUI_NO_WEBVIEW_COMPILE=1 lo desactiva (se usa `spork --print-html` como antes).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static CORE_JS: &str = include_str!("web/sporkc.core.js");
static TS_STRIP_JS: &str = include_str!("web/ts-strip.js");
static BOOTSTRAP: &str = include_str!("web/bootstrap.html");
const MARK: &str = "<!--spork-bootstrap-->";

static COMPILED: Mutex<Option<String>> = Mutex::new(None);
static ASSETS: Mutex<Option<HashMap<String, Vec<u8>>>> = Mutex::new(None);
static HEAD_INJECT: Mutex<String> = Mutex::new(String::new());

/// ¿Está activo el compilador en el WebView? (SPKUI_NO_WEBVIEW_COMPILE=1 lo desactiva)
pub fn enabled() -> bool { std::env::var_os("SPKUI_NO_WEBVIEW_COMPILE").is_none() }

/// ¿Esta entrada se compila en el WebView? (.htv/.htx siempre; .spk solo si es visual y no es un target nativo)
pub fn applicable(spk_file: &Path, src: &str) -> bool {
    if !enabled() { return false; }
    let ext = spk_file.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "htv" | "htx" => true,
        "spk" => {
            let nativo = src.lines().take(15).any(|l| {
                let t = l.trim_start().trim_start_matches('#').trim_start();
                ["@kt", "@rs", "@rust", "@wasi", "@py", "@pwa", "@worker"].iter().any(|tag| t.starts_with(tag))
            });
            let visual = src.lines().any(|l| {
                let t = l.trim();
                let Some(rest) = t.strip_prefix("import") else { return false };
                let m = rest.trim().trim_matches(|c| c == '"' || c == '\'');
                m == "web" || m == "gui"
            });
            visual && !nativo
        }
        _ => false,
    }
}

pub fn bootstrap_for(entry: &str) -> String {
    BOOTSTRAP.replace("__ENTRY__", &entry.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn is_bootstrap(html: &str) -> bool { html.contains(MARK) }

/// Texto que debe ir justo después de <head> en la página ya compilada (p. ej. window.__spkui_args).
pub fn set_head_inject(s: String) { *HEAD_INJECT.lock().unwrap() = s; }

/// Página compilada (si el bootstrap ya la ha entregado).
pub fn compiled_html() -> Option<String> {
    let h = COMPILED.lock().unwrap().clone()?;
    let inj = HEAD_INJECT.lock().unwrap().clone();
    Some(if inj.is_empty() { h } else { h.replacen("<head>", &format!("<head>{inj}"), 1) })
}

/// Asset generado por el compilador (ruta relativa, p. ej. «assets/chart.js»).
pub fn asset(rel: &str) -> Option<(Vec<u8>, &'static str)> {
    let g = ASSETS.lock().unwrap();
    let bytes = g.as_ref()?.get(rel.trim_start_matches('/'))?.clone();
    let ext = Path::new(rel).extension().and_then(|e| e.to_str()).unwrap_or("");
    Some((bytes, crate::mime_for_ext(ext)))
}

fn send(stream: &mut TcpStream, status: u16, ct: &str, body: &[u8]) {
    let reason = if status == 200 { "OK" } else if status == 404 { "Not Found" } else { "Bad Request" };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ct}\r\nCache-Control: no-store\r\nContent-Length: {}\r\n\r\n",
        body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

/// Carpetas donde buscar «libs/<nombre>.spk» (el «/spork» del compilador): SPKUI_LIBS, junto a spork.exe/esta DLL, C:\spork.
fn spork_roots() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    if let Some(p) = std::env::var_os("SPKUI_LIBS") { v.push(PathBuf::from(p)); }
    if let Some(p) = std::env::var_os("SPORK_EXE") { if let Some(d) = Path::new(&p).parent() { v.push(d.to_path_buf()); } }
    if let Some(p) = std::env::var_os("SPKUI_DLL").or_else(|| std::env::var_os("VSPK_DLL")) { if let Some(d) = Path::new(&p).parent() { v.push(d.to_path_buf()); } }
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { v.push(d.to_path_buf()); } }
    if cfg!(windows) { v.push(PathBuf::from(r"C:\spork")); }
    v
}

fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue };
        acc = (acc << 6) | v as u32; bits += 6;
        if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); acc &= (1 << bits) - 1; }
    }
    out
}

fn store_compiled(stream: &mut TcpStream, head: &[u8]) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let Some(hend) = head.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4) else { return send(stream, 400, "text/plain", b"bad request") };
    let hdr = String::from_utf8_lossy(&head[..hend]).to_ascii_lowercase();
    let len: usize = hdr.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    let mut body: Vec<u8> = head[hend..].to_vec();
    let mut tmp = [0u8; 65536];
    while body.len() < len {
        match stream.read(&mut tmp) { Ok(0) | Err(_) => break, Ok(n) => body.extend_from_slice(&tmp[..n]) }
    }
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) else { return send(stream, 400, "text/plain", b"json invalido") };
    let Some(html) = v["html"].as_str() else { return send(stream, 400, "text/plain", b"falta html") };
    let mut map: HashMap<String, Vec<u8>> = HashMap::new();
    if let Some(obj) = v["assets"].as_object() {
        for (k, a) in obj {
            if let Some(t) = a["t"].as_str() { map.insert(k.clone(), t.as_bytes().to_vec()); }
            else if let Some(b) = a["b"].as_str() { map.insert(k.clone(), b64_decode(b)); }
        }
    }
    *ASSETS.lock().unwrap() = Some(map);
    *COMPILED.lock().unwrap() = Some(html.to_string());
    send(stream, 200, "text/plain", b"ok");
}

fn serve_fs(stream: &mut TcpStream, path: &str, query: &str, spk_dir: &Path) {
    let rest = &path["/__fs/".len()..];
    let Some((root, rel)) = rest.split_once('/').or(Some((rest, ""))) else { return send(stream, 404, "text/plain", b"") };
    let rel = crate::urlenc_decode(rel);
    if rel.split(|c| c == '/' || c == '\\').any(|s| s == "..") { return send(stream, 404, "text/plain", b""); }
    let candidates: Vec<PathBuf> = match root {
        "app" => vec![spk_dir.join(&rel)],
        "spork" => spork_roots().into_iter().map(|r| r.join(&rel)).collect(),
        _ => vec![],
    };
    let op = query.split('&').find_map(|kv| kv.strip_prefix("op=")).unwrap_or("read");
    let Some(found) = candidates.into_iter().find(|p| p.exists()) else { return send(stream, 404, "text/plain", b"") };
    match op {
        "stat" => send(stream, 200, "text/plain", b""),
        "read" => match std::fs::read(&found) {
            Ok(b) => send(stream, 200, "text/plain; charset=utf-8", &b),
            Err(_) => send(stream, 404, "text/plain", b""),
        },
        _ => send(stream, 404, "text/plain", b""),
    }
}

/// Rutas especiales del compilador en el WebView. true = ya respondida.
pub fn handle(stream: &mut TcpStream, head: &[u8], full_path: &str, spk_dir: &Path) -> bool {
    let path = full_path.split('?').next().unwrap_or("/");
    let query = full_path.splitn(2, '?').nth(1).unwrap_or("");
    match path {
        "/__sporkc.core.js" => { send(stream, 200, "application/javascript; charset=utf-8", CORE_JS.as_bytes()); true }
        "/__ts-strip.js" => { send(stream, 200, "application/javascript; charset=utf-8", TS_STRIP_JS.as_bytes()); true }
        "/__compiled" => { store_compiled(stream, head); true }
        p if p.starts_with("/__fs/") => { serve_fs(stream, p, query, spk_dir); true }
        _ => false,
    }
}
