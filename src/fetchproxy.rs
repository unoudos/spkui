//! fetch() sin CORS para la página: sobrescribe window.fetch y manda las peticiones a otros orígenes por un
//! endpoint del servidor local (/__spkui_fetch) que las hace con reqwest. Sirve igual en Windows, Linux y macOS.
//!
//! · La página (servida desde http://127.0.0.1:PUERTO/) pide a ese mismo origen → no hay CORS.
//! · Método, cabeceras y cuerpo viajan tal cual. Las cabeceras que el navegador prohíbe fijar (Referer, Cookie,
//!   User-Agent, Origin…) van con el prefijo `x-spkui-h-` y se envían sin prefijo al servidor remoto.
//! · La respuesta conserva el código de estado; las cabeceras remotas vuelven con prefijo `x-spkui-r-`.
//! · Token aleatorio por ventana: otras webs abiertas en el navegador no pueden usar este proxy.
//! Límites actuales: la respuesta llega entera (sin streaming); XMLHttpRequest y WebSocket no se tocan.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

const MAX_BODY: usize = 64 * 1024 * 1024;

/// Código JS que se añade al script de inicio. __PORT__ y __TOKEN__ se sustituyen antes de inyectarlo.
pub const SHIM_JS: &str = r#"
(function () {
  var O = 'http://127.0.0.1:__PORT__', T = '__TOKEN__';
  if (location.origin !== O || window.__spkui_fetch_patched) return;
  window.__spkui_fetch_patched = true;
  var nativeFetch = window.fetch.bind(window);
  function remote(u) {
    try {
      var x = new URL(u, location.href);
      return ((x.protocol === 'http:' || x.protocol === 'https:') && x.origin !== location.origin) ? x.href : null;
    } catch (e) { return null; }
  }
  window.fetch = function (input, init) {
    init = init || {};
    var req = (typeof Request !== 'undefined' && input instanceof Request) ? input : null;
    var url = remote(req ? req.url : String(input));
    if (!url) return nativeFetch(input, init);
    var method = String(init.method || (req && req.method) || 'GET').toUpperCase();
    var out = new Headers();
    new Headers(init.headers || (req && req.headers) || undefined).forEach(function (v, k) {
      out.set(k === 'content-type' ? 'content-type' : 'x-spkui-h-' + k, v);
    });
    var redirect = init.redirect || (req && req.redirect) || 'follow';
    if (redirect !== 'follow') out.set('x-spkui-redirect', redirect);
    function go(body) {
      var bodyless = (method === 'GET' || method === 'HEAD');
      return nativeFetch(O + '/__spkui_fetch?t=' + T + '&m=' + method + '&url=' + encodeURIComponent(url), {
        method: bodyless ? method : 'POST', headers: out, body: bodyless ? undefined : body,
        signal: init.signal || (req && req.signal) || undefined
      }).then(function (r) {
        var err = r.headers.get('x-spkui-error');
        if (err) throw new TypeError('Failed to fetch: ' + err);
        var hd = new Headers();
        r.headers.forEach(function (v, k) {
          if (k.indexOf('x-spkui-r-') === 0) { try { hd.append(k.slice(10), v); } catch (e) {} }
        });
        var st = r.status;
        var resp = new Response((st === 101 || st === 204 || st === 205 || st === 304) ? null : r.body,
                                { status: st, statusText: r.statusText, headers: hd });
        var fu = r.headers.get('x-spkui-final-url');
        if (fu) { try { Object.defineProperty(resp, 'url', { value: fu }); } catch (e) {} }
        return resp;
      });
    }
    if (req && init.body == null && method !== 'GET' && method !== 'HEAD') return req.clone().arrayBuffer().then(go);
    return go(init.body != null ? init.body : null);
  };
})();
"#;

/// Token aleatorio por ventana (evita que otras webs usen el proxy; no es un secreto criptográfico).
pub fn new_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::new();
    for i in 0..2u32 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        h.write_u32(std::process::id());
        h.write_u32(i);
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

fn pct_decode_utf8(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz");
            if let Ok(n) = u8::from_str_radix(hex, 16) {
                out.push(n);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii() && !c.is_ascii_control() { c } else { ' ' }).collect()
}

fn reply(stream: &mut TcpStream, status: u16, reason: &str, extra: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\n{extra}Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

/// `first` = lo ya leído de la conexión (línea de petición + cabeceras + parte del cuerpo).
pub fn handle(stream: &mut TcpStream, first: &[u8], full_path: &str, token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));

    let Some(pos) = first.windows(4).position(|w| w == b"\r\n\r\n") else {
        return reply(stream, 431, "Request Header Fields Too Large", "", b"cabeceras incompletas");
    };
    let head = String::from_utf8_lossy(&first[..pos]).to_string();
    let mut body: Vec<u8> = first[pos + 4..].to_vec();
    let mut hdrs: Vec<(String, String)> = Vec::new();
    for line in head.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            hdrs.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }

    let query = full_path.splitn(2, '?').nth(1).unwrap_or("");
    let (mut t, mut m, mut url) = (String::new(), String::from("GET"), String::new());
    for kv in query.split('&') {
        if let Some((k, v)) = kv.split_once('=') {
            match k {
                "t" => t = pct_decode_utf8(v),
                "m" => m = pct_decode_utf8(v),
                "url" => url = pct_decode_utf8(v),
                _ => {}
            }
        }
    }
    if t != token {
        return reply(stream, 403, "Forbidden", "", b"token invalido");
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return reply(stream, 400, "Bad Request", "", b"url no valida");
    }

    let cl: usize = hdrs.iter().find(|(k, _)| k == "content-length").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
    if cl > MAX_BODY {
        return reply(stream, 413, "Payload Too Large", "", b"cuerpo demasiado grande");
    }
    let mut chunk = [0u8; 16384];
    while body.len() < cl {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(k) => body.extend_from_slice(&chunk[..k]),
        }
    }
    body.truncate(cl);

    let timeout = hdrs.iter().find(|(k, _)| k == "x-spkui-timeout").and_then(|(_, v)| v.parse::<u64>().ok()).unwrap_or(30).clamp(1, 600);
    let follow = hdrs.iter().find(|(k, _)| k == "x-spkui-redirect").map(|(_, v)| v == "follow").unwrap_or(true);
    let policy = if follow { reqwest::redirect::Policy::default() } else { reqwest::redirect::Policy::none() };
    let client = match reqwest::blocking::Client::builder().timeout(Duration::from_secs(timeout)).redirect(policy).build() {
        Ok(c) => c,
        Err(e) => return reply(stream, 502, "Bad Gateway", &format!("x-spkui-error: {}\r\n", clean(&e.to_string())), b""),
    };
    let method = match reqwest::Method::from_bytes(m.to_ascii_uppercase().as_bytes()) {
        Ok(x) => x,
        Err(_) => return reply(stream, 400, "Bad Request", "", b"metodo no valido"),
    };

    let mut rb = client.request(method.clone(), &url);
    let mut has_ua = false;
    for (k, v) in &hdrs {
        if let Some(name) = k.strip_prefix("x-spkui-h-") {
            if name == "accept-encoding" {
                continue; // el cuerpo vuelve sin descomprimir: no pedimos compresión
            }
            if name == "user-agent" {
                has_ua = true;
            }
            rb = rb.header(name, v.as_str());
        } else if k == "content-type" {
            rb = rb.header("content-type", v.as_str());
        }
    }
    if !has_ua {
        rb = rb.header("User-Agent", "spkui/1.0");
    }
    if method != reqwest::Method::GET && method != reqwest::Method::HEAD {
        rb = rb.body(body);
    }

    match rb.send() {
        Err(e) => reply(stream, 502, "Bad Gateway", &format!("x-spkui-error: {}\r\n", clean(&e.to_string())), b""),
        Ok(resp) => {
            let status = resp.status();
            let mut extra = String::new();
            if let Some(ct) = resp.headers().get("content-type").and_then(|v| v.to_str().ok()) {
                extra.push_str(&format!("Content-Type: {}\r\n", clean(ct)));
            }
            for (k, v) in resp.headers() {
                let name = k.as_str();
                if matches!(name, "content-length" | "transfer-encoding" | "connection" | "keep-alive") {
                    continue;
                }
                if let Ok(val) = v.to_str() {
                    extra.push_str(&format!("x-spkui-r-{}: {}\r\n", name, clean(val)));
                }
            }
            extra.push_str(&format!("x-spkui-final-url: {}\r\n", clean(resp.url().as_str())));
            let payload = if method == reqwest::Method::HEAD {
                Vec::new()
            } else {
                resp.bytes().map(|b| b.to_vec()).unwrap_or_default()
            };
            reply(stream, status.as_u16(), status.canonical_reason().unwrap_or("OK"), &extra, &payload);
        }
    }
}
