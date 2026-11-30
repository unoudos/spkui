# vspk

> **Beta 0.2.0-beta.1** — en desarrollo activo: puede haber fallos y cambios. Cualquier comentario o error, en los *issues* del repositorio.

Ventanas de escritorio con **HTML/CSS/JS** desde cualquier lenguaje, sin Electron: una librería nativa (`vspk.dll` / `libvspk.so` / `libvspk.dylib`)
que usa el WebView del sistema (WebView2 · WebKitGTK · WKWebView) y se carga desde **Python, PHP, Go, TypeScript/Bun, Julia, V, C** y Rust.

- La página llama al programa con `vspk_emit(nombre, datos)`; el programa responde con `eval` (ejecuta JS en la página, seguro desde cualquier hilo).
- `fetch` en la página **no tiene restricciones CORS**: puede leer cualquier API directamente.
- Mismas 6 funciones en todos los lenguajes: `run_html`, `open`, `eval`, `close`, `set_message_callback`, `version`.

## API de la DLL
```c
int vspk_run_html(const char* html, const char* title, uint32_t w, uint32_t h, const char* base_dir, uint32_t flags); // bloquea hasta cerrar
int vspk_open(const char* ruta, uint32_t flags);          // .htv / .spk / .wsk (los .spk necesitan spork.exe)
int vspk_eval(const char* js);                            // JS en la página, desde cualquier hilo
int vspk_close(void);
void vspk_set_message_callback(void (*cb)(const char* nombre, const char* datos, void* user), void* user);
const char* vspk_version(void);
```
`flags`: `1` devtools · `2` sin bordes · `4` siempre encima · `8` (Linux) `WEBKIT_DISABLE_DMABUF_RENDERER=1`.

## Compilar la librería
```
cargo build --release          # → target/release/vspk.dll  (Linux: libvspk.so · macOS: libvspk.dylib)
```
Linux: `./build-linux.sh` (instala libwebkit2gtk y compila). CI en `.github/workflows` (Windows, Ubuntu 22.04/24.04, macOS).

## Ejemplo mínimo
```python
# python/examples/contador.py
import vspk
n = 0
def on_msg(nombre, datos):
    global n
    n = n + 1 if nombre == "mas" else 0
    vspk.eval(f"document.getElementById('n').textContent = {n}")
vspk.on_message(on_msg)
vspk.run('<h1 id=n>0</h1><button onclick="vspk_emit(\'mas\',{})">+1</button>', "Contador", 360, 260)
```
En `*/examples/` hay el mismo contador en cada lenguaje, además de `echo` (canal página↔programa) e `iss_tracker` (datos en vivo sin bloquear la ventana).

## Dónde busca la librería
Variable `VSPK_DLL` → junto al ejecutable/script → `lib/` → `target/release` → en Windows `C:\spork` y `C:\spork_studio`.

| Lenguaje | Carpeta | Cómo se usa |
|---|---|---|
| Python | `python/` | `import vspk` (ctypes) |
| PHP | `php/` | `Vspk\Vspk::run(...)` — `php -d extension=ffi -d ffi.enable=1 script.php` (PHP no tiene hilos: usa un proceso aparte para trabajo largo) |
| Go | `go/` | `vspk.Run(...)` con purego, sin cgo — ver `go/compila.txt` |
| TypeScript/Bun | `ts/` | `bun run ts/examples/contador.ts` (bun:ffi) |
| Julia | `julia/` | `using Vspk` |
| V | `v/` | `import vspk` (dl, sin compilador de C extra) — `v -path ".|@vlib|@vmodules" run v/examples/contador.v` |
| C | `c/` | cabecera `vspk_dll.h` (en `c/examples/*/`) — ver `c/compila.txt` |

## Licencia
MIT · Victor ([@uno_u_dos](https://github.com/unoudos)). Dependencias de terceros en `THIRD_PARTY_LICENSES.md`.
