# Cambios — 0.2.0-beta.1: varias ventanas en la DLL

- **`src/ffi.rs`** — la DLL ya no se limita a una ventana por proceso. Cada ventana tiene un id y su propio canal de JS.
  Llama a `vspk_open*` / `vspk_run_html*` desde hilos distintos (Windows y Linux; en macOS el bucle de eventos solo puede vivir en el hilo principal → una ventana).
  - `vspk_eval` / `vspk_close` / `vspk_set_message_callback` siguen igual: apuntan a la ventana del hilo (dentro de un callback) o a la última abierta.
  - Nuevos: `vspk_current_window`, `vspk_eval_to(id, js)`, `vspk_close_window(id)`, `vspk_set_message_callback_ex(cb, user)` (el callback recibe el id),
    `vspk_open_win(path, flags, &id)` y `vspk_run_html_win(..., &id)`.
- **Kotlin (`import "vspk"`)** — quitado el límite de una ventana: cada `spawn` abre su ventana en un hilo con `vspk_open`.

# Cambios — capa `vspk-ui` (nov 2026)

Apps con ventana en ~10 líneas, en muchos lenguajes, con los nombres de etiquetas y atributos de HTML.
Todo comparte el mismo vocabulario (`c/ui/UI.md`) y el mismo renderer (`c/ui/ui.js`).
El modo clásico sigue funcionando: puedes seguir usando tu propio HTML con `vspk_run_html`.

## Núcleo

- **`c/ui/ui.js`** — renderer único: `Ui.build(árbol)`, `Ui.set`, `Ui.plot`, `Ui.push`, `Ui.every`/`Ui.cancel`.
  - Nuevo `Ui.on(id, fn)`: manejadores locales por id de widget; `"*"` los recibe todos y `"ui:ready"` salta al terminar de construir.
  - Los eventos de un widget llegan al lenguaje como `{v: valor}`.
  - Sin logs `ui:` ruidosos en consola.
- **`src/lib.rs`** — el servidor interno sirve `/ui.js` incrustado (ruta `../c/ui/ui.js`), así que ya no hace falta junto al exe.
  También responde 204 al favicon cuando no hay icono (antes: 404 y una línea de log en cada arranque).
  La DLL ya está recompilada con el `ui.js` nuevo (incluye `Ui.on`).
- **`c/ui/UI.md`** — vocabulario compartido, tabla de convenciones por lenguaje y sección de Spork `window`.
- **`c/ui/check_ui.js`** — comprobación del vocabulario (140 casos) con jsdom.

## Enlaces por lenguaje

Cada uno usa la forma más natural de su lenguaje para anidar widgets.

| Lenguaje | Fichero | Estilo |
|---|---|---|
| C | `c/ui/vspk_ui.h` | `UI_ROW { … }` |
| Python | `python/src/vspk/ui.py` | `with ui.row():` |
| TypeScript/JS | `ts/src/ui.ts` (+ export `./ui` en `package.json`) | closures |
| PHP | `php/src/Ui.php` | closures |
| V | `v/vspk/ui.v` | `u.row() … u.end()` |
| Julia | `julia/src/Ui.jl` | `row() do … end` (`bind_text`, `run_ui`, `eval_js`, `close_window`) |
| Go | `go/ui/ui.go` | `ui.Row(func(){…})`, `ui.RowA(ui.A{…}, fn)`, `ui.On/OnClick/OnReady/OnAny` |

## Ejemplos

- `ui_contador` en todos los lenguajes (ventana mínima con un contador).
- `ui_frecuencias` en todos los lenguajes (receptor con barrido de frecuencias y gráfica):
  - **Promediar** ahora funciona de verdad: media móvil exponencial (`0.8·prom + 0.2·nuevo`).
  - El barrido usa un **paso entero** (`freq = round(430 + paso·0.1, 1)`, termina en `paso ≥ 100`), sin errores de redondeo en coma flotante.
  - Mismo contrato en todos los lenguajes y en Spork.
- C: `c/ui/demo_ui.c` (+ `compila.cmd`, `depura.cmd`), `c/demo/`, `c/analizador/demo_fft.c`.

## Spork: bloque `window`

- `spork/ui_contador.spk` y `spork/ui_frecuencias.spk` (+ `.html` generado).
- Sintaxis: `window "Título", ancho, alto { … }` con argumentos posicionales por etiqueta y `nombre: valor`;
  `state "k", v` para el estado; el programa va dentro de la página con `ui.on/set/get/every/cancel/plot_data/push`.
- El compilador se actualizó en el repo de Spork (`src/core/window.ts`, `assets`, `emitter_web`, `spork_core`, `spork.ts`, README):
  el compilador en JS embebido (`src/web/sporkc.core.js`) se regeneró con `sync:vspk` y aquí lleva el soporte de `window`.

## Notas

- Se unificaron las carpetas: `vspk` es ahora el único repo; los duplicados quedaron en `old/duplicados/`.
- `v/` solo cambia de modo de fichero (sin cambios de contenido).
