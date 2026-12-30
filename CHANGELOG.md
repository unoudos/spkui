# Cambios — 0.8.1: icono en Linux (dic 2026)

- Linux: las ventanas sin icono propio muestran el ⚡ de spkui, como en Windows.

# Cambios — 0.7.5: ventana en iOS (dic 2026)

- iOS: la ventana ya se ve (simulador). La ventana y el WebView se crean después de arrancar la app.
- `tao` 0.38.0, `wry` 0.58, `muda` 0.22, `rfd` 0.18 y `gtk` 0.19 (Linux).

# Cambios — 0.4.0-beta.4: arreglo de ui.js y azulado (dic 2026)

- `ui.js`: la 0.4.0-beta.3 se rompía al cargarse (`ACCENTS` se usaba antes de definirse). Arreglado; usa la beta.4 y no la beta.3.
- `spork.css`: el acento `azulado` pasa a un cian turquesa (`#22c1e0` oscuro, `#00799a` claro), porque se parecía demasiado al verde.
- `spork.min.css` sincronizado en spkui, spkui-android y spork-ui.

# Cambios — 0.4.0-beta.3: colores de acento (dic 2026)

- `spork.css` y `spork.js` (spork-ui): acentos de color `verde`, `azul`, `ambar` y `azulado`, con versión clara y oscura (`<html data-accent="azul">`, `Spork.accent("azul")`). Sin acento queda el estándar.
- `ui.js`: `Ui.theme("azul")`, `Ui.accent("azul")`, `Ui.accents` y `accent` en `Ui.build({ accent: "azul" })`.
- `spork.css`: separación base de 8 px (derecha y abajo) en botones, cuadros, selectores y deslizadores sueltos, para que no queden pegados. No se aplica dentro de `.sz-row`, `.sz-col`, `.sz-grid`, `.sz-card` ni contenedores flex/grid (ya tienen `gap`), ni a controles por coordenadas (`.spk-ctrl`).
- spork-ui sube a la 4.6 (`Spork.version`); `spork.min.css` y `spork.min.js` sincronizados en spkui y spkui-android.

# Cambios — 0.4.0-beta.2: aspecto común de los widgets (dic 2026)

- `ui.js` y `spork.css`: controles de una sola altura (30 px en PC, 38 px en móvil) y misma letra; botones con esquinas de 5 px (ya no en píldora), secundarios en gris neutro y destacados con tinte suave del primario; tarjetas e inputs más compactos; deslizadores de ancho fijo dentro de las filas. El layout `wide` no cambia.
- `spork.min.js` y `spork.min.css` sincronizados con la versión de spork-ui (4 dic 2026) en spkui y spkui-android.

# Cambios — 0.4.0-beta.1: web de spkui (dic 2026)

- Web del proyecto en `docs/` (GitHub Pages). Sin cambios en la librería respecto a 0.3.2-beta.1.

# Cambios — 0.3.2-beta.1: rutas del anfitrión solo para la app (dic 2026)

- Seguridad: las rutas de `spkui_set_route_handler`, `/cb/*` y `/events` ya no mandan `Access-Control-Allow-Origin: *` (salvo la cabecera que traiga el propio flujo de `/events`) y responden 403 si la petición no es de la propia app: `Host` local y, cuando vienen, `Origin` propio y `Sec-Fetch-Site` `same-origin` o `none`.
- Esto incluye una redirección desde otra web de vuelta al servidor local (por ejemplo, un retorno de OAuth en la misma ventana): ahora recibe 403.

# Cambios — 0.3.1-beta.1: seguridad de los archivos de la app (dic 2026)

- Seguridad: una ruta como `/....//x` se saltaba el filtro de `../` y leía archivos de fuera de la carpeta de la app. Ahora se rechazan (403) `..`, unidades (`C:`) y componentes formados solo por puntos o espacios.
- Los archivos de la app ya no se sirven con `Access-Control-Allow-Origin: *` ni `Cross-Origin-Resource-Policy: cross-origin`, y exigen `Host` `127.0.0.1` o `localhost`.

# Cambios — 0.3.0-beta.1: seguridad de /proxy (dic 2026)

- Seguridad: `/proxy?url=` no pedía token y respondía con CORS `*`; otra web que acertara el puerto podía usar spkui para hacer peticiones (también a la red local) y leer la respuesta. Ahora exige `/proxy?t=<token>&url=` (token propio, distinto del de la ventana) y que `Host` sea `127.0.0.1` o `localhost`, y ya no manda `Access-Control-Allow-Origin`.
- El HTML principal (`/`) lleva ese token al reescribir `spk://proxy/`: solo se sirve a este `Host` y sin CORS.
- Quien escribiera `/proxy?url=` a mano debe usar `spk://proxy/` en el HTML principal.

# Cambios — API de Rust (dic 2026)

- **`spkui::command(nombre, |args| …)`**: comandos propios desde Rust, sin `unsafe` ni callbacks en C. La página los llama con `__spkui.invoke(nombre, args)`.
  Se consultan antes que el gancho `spkui_set_command_handler`, así que no cambian nada a quien ya lo usa.
- **`Options`** gana `args` (llegan a la página en `window.__spkui_args`), `icon`, `min_size`, `position`, `fullscreen`, `transparent` y `data_dir`.
- **Feature `sql`** (opcional, desactivada por defecto): `sqlOpen`, `sqlExec`, `sqlQuery`, `sqlClose` y `sqlPing` integrados con SQLite (`rusqlite`), para apps en Rust que no pasan por `spork.exe`.
  `spork.exe` sigue poniendo el suyo; la feature solo está pensada para quien usa `spkui` como crate.
- Ejemplo nuevo: `examples/command.rs`.

# Cambios — spkui reducido a núcleo (dic 2026)

- Desaparecen `spkui.exe`, el CLI, el launcher y el editor. `spkui_open*` / `vspk_open*` salen de la DLL y de todos los bindings.
- Pasan a `run` (spork.exe): abrir .htv/.htx/.spk/.wsk, frontmatter, compilador en el WebView, sidecar de Bun, SQLite, serie, BLE, wifiScan y ping.
- Nuevo gancho C para anfitriones: `spkui_run_window`, `spkui_set_command_handler`, `spkui_set_route_handler`, `spkui_set_closed_handler`, `spkui_reply`, `spkui_reply_http`.
- Seguridad: `/invoke` ya no es un servidor aparte con CORS `*` y sin credenciales. Lo atiende el servidor de assets (mismo origen) y exige la cabecera `X-Spkui-Token`, un token aleatorio por ventana (`window.__spkui_token`). El WebSocket exige `?t=<token>`. Una web externa o un proceso sin el token recibe 403.
- Menos puertos por ventana: sin el de `/invoke` y se borra el servidor muerto que escuchaba en `0.0.0.0`.
- Se quedan en el núcleo: ventana, servidor de assets, `fetch` sin CORS, `proc`, menús nativos (muda), notificaciones, `watch`, diálogos, portapapeles.

## Renombrado vspk → spkui

### Retirado
- **SQLite** (feature `sql`, `src/sql.rs`, `__spkui.sql` y `Options::data_dir`): spk lleva su propio SQLite (módulo `sql`, en Rust) y las páginas lo usan con `__spkui.invoke('sql', …)`. `Ui.persist` sigue funcionando: sin los comandos `sqlOpen*` guarda en el `localStorage` de la ventana.
- Todo pasa a llamarse spkui (librería, funciones `spkui_*`, `window.spkui_emit`, `SPKUI_*`, paquete `spkui`).
- Alias de retrocompatibilidad: símbolos `vspk_*` en la DLL, `window.vspk_emit`, `VSPK_DLL`, paquete Python `vspk`.

# Cambios — 0.2.0-beta.1: varias ventanas en la DLL

- **`src/ffi.rs`** — la DLL ya no se limita a una ventana por proceso. Cada ventana tiene un id y su propio canal de JS.
  Llama a `spkui_open*` / `spkui_run_html*` desde hilos distintos (Windows y Linux; en macOS el bucle de eventos solo puede vivir en el hilo principal → una ventana).
  - `spkui_eval` / `spkui_close` / `spkui_set_message_callback` siguen igual: apuntan a la ventana del hilo (dentro de un callback) o a la última abierta.
  - Nuevos: `spkui_current_window`, `spkui_eval_to(id, js)`, `spkui_close_window(id)`, `spkui_set_message_callback_ex(cb, user)` (el callback recibe el id),
    `spkui_open_win(path, flags, &id)` y `spkui_run_html_win(..., &id)`.
- **Kotlin (`import "spkui"`)** — quitado el límite de una ventana: cada `spawn` abre su ventana en un hilo con `spkui_open`.

# Cambios — capa `spkui-ui` (nov 2026)

Apps con ventana en ~10 líneas, en muchos lenguajes, con los nombres de etiquetas y atributos de HTML.
Todo comparte el mismo vocabulario (`c/ui/UI.md`) y el mismo renderer (`c/ui/ui.js`).
El modo clásico sigue funcionando: puedes seguir usando tu propio HTML con `spkui_run_html`.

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
| C | `c/ui/spkui_ui.h` | `UI_ROW { … }` |
| Python | `python/src/spkui/ui.py` | `with ui.row():` |
| TypeScript/JS | `ts/src/ui.ts` (+ export `./ui` en `package.json`) | closures |
| PHP | `php/src/Ui.php` | closures |
| V | `v/spkui/ui.v` | `u.row() … u.end()` |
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
  el compilador en JS embebido (`src/web/sporkc.core.js`) se regeneró con `sync:spkui` y aquí lleva el soporte de `window`.

## Notas

- Se unificaron las carpetas: `spkui` es ahora el único repo; los duplicados quedaron en `old/duplicados/`.
- `v/` solo cambia de modo de fichero (sin cambios de contenido).
