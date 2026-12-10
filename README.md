# spkui

> **Antes se llamaba vspk.** Retrocompatibilidad: la DLL sigue exportando los símbolos `vspk_*`, existe `window.vspk_emit`, se lee `VSPK_DLL` y el paquete Python `vspk` reexporta `spkui`.

> **Beta 0.3.2-beta.1** — en desarrollo activo: puede haber fallos y cambios. Cualquier comentario o error, en los *issues* del repositorio.

Ventanas de escritorio con **HTML/CSS/JS** desde cualquier lenguaje, sin Electron: una librería nativa (`spkui.dll` / `libspkui.so` / `libspkui.dylib`)
que usa el WebView del sistema (WebView2 · WebKitGTK · WKWebView) y se carga desde **Python, PHP, Go, TypeScript/Bun, Julia, V, C, C++, Java, C#** y Rust.

- La página llama al programa con `spkui_emit(nombre, datos)`; el programa responde con `eval` (ejecuta JS en la página, seguro desde cualquier hilo).
- `fetch` en la página **no tiene restricciones CORS**: puede leer cualquier API directamente.
- Mismas 5 funciones en todos los lenguajes: `run_html`, `eval`, `close`, `set_message_callback`, `version`.

## Instalación por lenguaje
La librería nativa (`spkui.dll` / `libspkui.so` / `libspkui.dylib`) se publica en cada release de GitHub con su `SHA256SUMS`.
Los paquetes la **descargan solos la primera vez** (se verifica el SHA256 y queda en `~/.cache/spkui/<versión>/`, o `%LOCALAPPDATA%\spkui` en Windows).
`SPKUI_DLL=ruta` usa una librería local · `SPKUI_NO_DOWNLOAD=1` desactiva la descarga · `SPKUI_RELEASE_URL=` usa un espejo propio.

| Lenguaje | Instalar | Uso |
|---|---|---|
| Python | `pip install spkui` (la wheel ya trae la librería) | `import spkui` |
| TypeScript / Bun / Deno / Node | `bun add spkui` · `npm i spkui` | `import { run } from "spkui"` |
| PHP | `composer require unoudos/spkui` (PHP ≥ 7.4 con `ext-ffi`) | `use Spkui\Spkui;` |
| Go | `go get github.com/unoudos/spkui/go` | `import spkui "github.com/unoudos/spkui/go"` |
| Java | copiar `java/src/main/java/dev/spkui/Spkui.java` (necesita JNA; Maven Central, más adelante) | `Spkui.run(...)` |
| C# | `dotnet add package Spkui` | `Spkui.Run(...)` |
| C++ | copiar `cpp/spkui.hpp` | `#include "spkui.hpp"` |
| Julia | `Pkg.add(url="https://github.com/unoudos/spkui", subdir="julia")` | `using Spkui` |
| V | `v install unoudos.spkui` | `import spkui` |
| Rust | `cargo add spkui` | `spkui::run_html(...)` |
| C | `c/ui/spkui_dll.h` + cargar la librería | `spkui_run_html(...)` |

## API de la DLL
```c
int spkui_run_html(const char* html, const char* title, uint32_t w, uint32_t h, const char* base_dir, uint32_t flags); // bloquea hasta cerrar
int spkui_eval(const char* js);                            // JS en la página, desde cualquier hilo
int spkui_close(void);
void spkui_set_message_callback(void (*cb)(const char* nombre, const char* datos, void* user), void* user);
const char* spkui_version(void);

// Para anfitriones (spork.exe): la DLL es solo ventana + transporte; lo demás lo pone quien la carga.
int  spkui_run_window(const char* html, const char* config_json);   // title,width,height,…,dir,icon,ctx,bridge_port; bloquea
void spkui_set_command_handler(CommandCb cb, void* user);   // comandos de __spkui.invoke que el núcleo no conoce (sqlOpen, serialList…)
void spkui_set_route_handler(RouteCb cb, void* user);       // rutas HTTP del servidor local (compilador en el WebView, páginas generadas)
void spkui_set_closed_handler(ClosedCb cb, void* user);     // ventana cerrada: liberar estado
void spkui_reply(void* reply, int ok, const char* json_o_error);
void spkui_reply_http(void* reply, int status, const char* mime, const uint8_t* body, size_t len);
```
Abrir `.htv` / `.htx` / `.spk` / `.wsk` ya no lo hace spkui: lo hace `spork archivo` (spork.exe carga esta librería).
```c
```
`flags`: `1` devtools · `2` sin bordes · `4` siempre encima · `8` (Linux) `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

## Compilar la librería
```
cargo build --release          # → target/release/spkui.dll  (Linux: libspkui.so · macOS: libspkui.dylib)
```
Linux: `./build-linux.sh` (instala libwebkit2gtk y compila). CI en `.github/workflows` (Windows, Ubuntu 22.04/24.04, macOS).

## Ejemplo mínimo
```python
# python/examples/contador.py
import spkui
n = 0
def on_msg(nombre, datos):
    global n
    n = n + 1 if nombre == "mas" else 0
    spkui.eval(f"document.getElementById('n').textContent = {n}")
spkui.on_message(on_msg)
spkui.run('<h1 id=n>0</h1><button onclick="spkui_emit(\'mas\',{})">+1</button>', "Contador", 360, 260)
```
En `*/examples/` hay el mismo contador en cada lenguaje, además de `echo` (canal página↔programa) e `iss_tracker` (datos en vivo sin bloquear la ventana).

## Rust
```toml
[dependencies]
spkui = "0.3.2-beta.1"                          # ventana + fetch sin CORS + proc + diálogos…
# spkui = { version = "0.3.2-beta.1", features = ["sql"] }   # + SQLite integrado (sqlOpen/sqlExec/sqlQuery)
```
```rust
fn main() -> Result<(), spkui::Error> {
    // comando propio: la página lo llama con __spkui.invoke("suma", {a, b})
    spkui::command("suma", |a| Ok(spkui::json!(a["a"].as_f64().unwrap_or(0.0) + a["b"].as_f64().unwrap_or(0.0))));
    spkui::run_html(include_str!("app.html"), &spkui::Options {
        title: "Mi app".into(), width: 900, height: 600,
        min_size: Some((480, 320)),
        args: std::env::args().skip(1).collect(),   // → window.__spkui_args en la página
        ..Default::default()
    })
}
```
`Options`: `title`, `width`, `height`, `base_dir` (assets y carpeta donde `procOpen` puede ejecutar), `icon`, `min_size`, `position`, `fullscreen`, `frameless`, `transparent`, `always_on_top`, `devtools`, `args`, `data_dir` (bases de la feature `sql`).
`run_html` bloquea hasta cerrar la ventana y debe llamarse desde el hilo principal. Ver `examples/command.rs`.

## Dónde busca la librería
Variable `SPKUI_DLL` → junto al ejecutable/script → `lib/` → `target/release` → en Windows `C:\spork` y `C:\spork_studio`.

| Lenguaje | Carpeta | Cómo se usa |
|---|---|---|
| Python | `python/` | `import spkui` (ctypes) |
| PHP | `php/` | `Spkui\Spkui::run(...)` — `php -d extension=ffi -d ffi.enable=1 script.php` (PHP no tiene hilos: usa un proceso aparte para trabajo largo) |
| Go | `go/` | `spkui.Run(...)` con purego, sin cgo — ver `go/compila.txt` |
| TypeScript/Bun | `ts/` | `bun run ts/examples/contador.ts` (bun:ffi) |
| Julia | `julia/` | `using Spkui` |
| V | `v/` | `import spkui` (dl, sin compilador de C extra) — `v -path ".|@vlib|@vmodules" run v/examples/contador.v` |
| C | `c/` | cabecera `spkui_dll.h` (en `c/examples/*/`) — ver `c/compila.txt` |

## Licencia
MIT · Victor ([@uno_u_dos](https://github.com/unoudos)). Dependencias de terceros en `THIRD_PARTY_LICENSES.md`.
