# spkui-ui — nombres de widgets (comunes a todos los lenguajes)

Capa declarativa sobre `spkui.dll`: el programa (C, Python, PHP, JS, Go, V…) describe la ventana con **nombres y atributos de HTML**, sin escribir HTML, y `ui.js` la pinta con `spork.css`. El vocabulario está definido una sola vez, en `SCHEMA` de `ui.js`; este documento lo refleja y `check_ui.js` comprueba que coinciden.

Estado de la implementación: **C** (`spkui_ui.h`), **Python** (`spkui.ui`), **JS/TS** (`spkui/ui`), **PHP** (`Spkui\Ui`), **C#** (`Ui`) y **C++** (`spkui_ui.hpp`) hechos, **V** (`spkui.ui`), **Julia** (`Ui.jl`) y **Go** (`spkui/ui`) hechos. Todos usan estos nombres (ver «Convención por lenguaje»). **Spork** tiene el bloque `window { … }` (ver «Spork»).

## Dos modos (conviven)

- **HTML dentro** (como hasta ahora): escribes tu página y la abres con `spkui_run_html` / `spkui.run`. Control total.
- **Widgets** (esta capa): describes la ventana con llamadas y `ui.js` la pinta. Sin HTML.
- **Mezclados**: el widget `html` mete HTML propio en el árbol, `canvas` da un lienzo para dibujar a mano con `ui_eval` / `ui.eval`, y en tu propia página puedes cargar `ui.js` y llamar `Ui.build({...})` donde quieras.

`ui.js` va **incrustado en la DLL** (se sirve como `/ui.js`, igual que `spork.min.js`): no hace falta tenerlo junto al exe. Requiere una `spkui.dll` compilada con esa versión.

## Cómo funciona

1. El programa construye un árbol de etiquetas y lo entrega a la DLL (`ui_run` en C).
2. `ui.js` **valida** el árbol (atributos, tipos, ids), lo convierte (`"430"` → `430`) y lo pinta.
3. Cuando la ventana termina de construirse llega el evento `ui:ready` (sin datos): es el momento de cargar los datos iniciales. Un clic o un cambio llega al programa como evento: nombre = `id` del widget, datos = `{"v": valor}` (los botones no llevan `v`).
4. El programa cambia la ventana con `Ui.set`, `Ui.plot` y `Ui.push`.

### Estado y `bind`
- `input` y `select` crean un **estado con su mismo `id`**.
- `bind="clave"` hace que otro widget (`p`, `h1`…, `progress`, `alert`) **lea** ese estado. Puede haber varios lectores.
- Los `bind` se resuelven en la propia ventana, sin viaje al programa: arrastrar un slider actualiza la etiqueta al instante.
- Un estado que no es de ningún widget se declara al construir (`ui_state_num`, `ui_state_str`, `ui_state_bool` en C) y se cambia con `Ui.set`.
- En `text` de un widget con `bind`, `{}` es el valor: `text="Frecuencia: {} MHz"`.

### Reglas
- `id` es **único** por widget; solo letras, números y `_ . : -`.
- Los valores pueden mandarse como texto: `min="430"`, `checked="true"`; un atributo sin valor (`checked`, `disabled`) vale `true`.
- Cualquier error (atributo desconocido, valor no válido, id repetido…) se avisa al abrir la ventana, con sugerencia si parece una errata. Los avisos llegan al programa como eventos `ui:error` y `ui:warn`; la cabecera de C los imprime por `stderr`.

### Ventana: tema y disposición
Además de los widgets, el árbol lleva `theme` (`light` / `dark`), `primary` (color de acento) y `layout`:
- `app` (por defecto): centrada, con márgenes y controles grandes; aspecto de app móvil.
- `wide`: herramienta de escritorio a todo el ancho (editores, mezcladores, visores): sin márgenes, filas tipo barra de herramientas y controles compactos.

En JS: `Ui.build({ theme: "dark", layout: "wide", c: [...] })`.

### Recordar entre sesiones (`persist`)
`persist: true` en `input`, `select`, `textarea`, un botón `toggle`, `tabs`, `list` o `table` guarda su valor y lo recupera al abrir la ventana. Para cualquier otro estado: `Ui.persist("clave")`.
- **Con spkui** (escritorio compilado con `--features sql`, y Android) se guarda en **SQLite**: archivo `ui.db` en la carpeta de datos de la app, tabla `ui (app, clave, valor)` con el valor en JSON. Se puede abrir con DB Browser, copiar o leer desde el programa.
- **Sin SQLite** (navegador normal, o una dll sin `sql`) se guarda en el `localStorage` del navegador: unos 5 MB y se pierde si se borran los datos del navegador. Al pasar a SQLite, lo que hubiera en `localStorage` se copia solo.
- Si el árbol usa `persist`, la ventana se pinta después de leer lo guardado (unos milisegundos): espera a `ui:ready` antes de llamar a `Ui.set`.
- Es para estado de la interfaz y listas pequeñas. Para datos de verdad (búsquedas, relaciones, miles de filas) usa `__spkui.sql` directamente o tu programa.

## Atributos comunes

Valen en todas las etiquetas.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | | Identificador único; nombre del evento que recibe el programa. |
| `class` | str | | Clases CSS añadidas (por ejemplo de `spork.css`: `sz-btn-danger`). |
| `style` | str | | Estilo CSS en línea, añadido al del widget. |
| `title` | str | | Texto de ayuda al pasar el ratón (tooltip). |
| `grow` | num | | Dentro de un `row`, cuánto se estira para llenar el sitio libre (`1` = todo lo que quede). |
| `show` | str | | Visible solo mientras el estado `clave` sea verdadero; con `!clave`, al revés. Sin código: el programa hace `Ui.set("clave", true)`. |

## Contenedores

Admiten hijos. En cada lenguaje se escriben como un **bloque** del propio lenguaje, para que la estructura se vea en la indentación:

| Lenguaje | Bloque |
|---|---|
| C | `UI_ROW { ui_button("a", "A"); }` (macros `UI_DIV`, `UI_ROW`, `UI_COL`, `UI_CARD`, `UI_BOX(tag, attrs)`; también `ui_row()` … `ui_end()`) |
| Python | `with ui.row(): …` |
| Julia | `row() do … end` |
| Go | `ui.Row(func() { … })` (con atributos: `ui.RowA(ui.A{…}, func() { … })`) |
| Spork | `row { … }` |
| JS / TS, PHP, Go | `ui.row(() => { … })` (función anónima) |
| C++ | `ui::row([]{ … });` (con atributos: `ui::row({{"align","start"}}, []{ … });`) |
| C# | `Ui.Row(() => { … });` (con atributos: `Ui.Row(new { align = "start" }, () => { … });`) |
| Java | `Ui.row(() -> { … });` (con atributos al final: `Ui.row(() -> { … }, "align", "start");`) · `dev.spkui.Ui` |
| Kotlin | `Ui.row({ … })` (misma clase Java; con atributos: `Ui.row({ … }, "align", "start")`) |
| Rust | `ui::row(&[], || { … });` (con atributos: `&[("align", ui::json!("start"))]`) · `spkui::ui` |
| V | `u.row()` … `u.end()` (sin bloque: las funciones anónimas de V no capturan variables sin lista) |

En C no se puede salir de un bloque con `break`, `return` ni `goto`: se saltaría el cierre.

### `div`
Pila vertical sin adorno.

### `row` — *añadido (no es HTML)*
Fila horizontal con huecos; salta de línea si no cabe. Por defecto centra los hijos (aspecto de app móvil).

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `align` | start / center / end | | Alineación horizontal de los hijos (por defecto `center`). |

### `spacer` — *añadido (no es HTML)*
Hueco elástico dentro de un `row`: empuja lo que va detrás hasta el final (por ejemplo, el botón de tema a la derecha de una barra).

### `col` — *añadido (no es HTML)*
Columna con huecos.

### `card` — *añadido (no es HTML)*
Columna con fondo y borde de tarjeta (`sz-card`).

## Texto

Mismos atributos para `h1`, `h2`, `h3`, `p` y `span`.

### `h1`
Encabezado de nivel 1. Atributos de texto: ver tabla de `p`.

### `h2`
Encabezado de nivel 2. Atributos de texto: ver tabla de `p`.

### `h3`
Encabezado de nivel 3. Atributos de texto: ver tabla de `p`.

### `p`
Párrafo. Con `bind`, muestra el valor de un estado.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `text` | str | | Contenido. Con `bind`, plantilla donde `{}` es el valor. |
| `bind` | str | | Clave del estado que se muestra. |
| `dec` | num | | Decimales si el valor es un número. |

### `span`
Texto en línea. Mismos atributos que `p`.

### `hr`
Línea separadora. Sin atributos propios.

## Controles

### `button`
Botón. Al pulsarlo llega el evento `id` (sin `v`). Con `toggle` es un **conmutador**: crea el estado booleano `id`, se ve pulsado (clase `sz-on`) y el evento lleva `{"v": true/false}`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `text` | str | | Texto del botón (o plantilla con `{}` si hay `bind`). |
| `bind` | str | | Estado que muestra el texto (por ejemplo ▶ / ⏸ que cambia el programa con `Ui.set`). |
| `dec` | num | | Decimales del valor enlazado. |
| `variant` | filled / outlined / text / danger | | Aspecto (por defecto `filled`). |
| `size` | sm / lg | | Tamaño. |
| `disabled` | bool | | Desactivado. |
| `toggle` | bool | | Conmutador (silencio, solo, bucle…). |
| `checked` | bool | | Estado inicial de un conmutador. |
| `persist` | bool | | Recuerda el valor entre sesiones (ver «Recordar entre sesiones»). |

### `input`
Campo de entrada. Crea el estado `id`. Evento: `{"v": valor}` (número, texto o booleano según `type`).

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Necesario: es el estado y el evento. |
| `type` | range / text / number / password / checkbox / file | | `range` = slider. `file` = botón para elegir archivo (ver abajo). Por defecto `text`. |
| `value` | any | | Valor inicial (no en `checkbox`). |
| `checked` | bool | | Estado inicial de un `checkbox`. |
| `min` | num | | Mínimo (`range`, `number`). Por defecto 0 en `range`. |
| `max` | num | | Máximo. Por defecto 100 en `range`. |
| `step` | num | | Paso; mayor que 0. Sin él, el slider es continuo. |
| `placeholder` | str | | Texto de ayuda (`text`, `password`, `number`). |
| `disabled` | bool | | Desactivado. |
| `live` | bool | | `range`: avisa mientras arrastras (por defecto sí). `text`: avisa en cada tecla (por defecto solo al terminar). |
| `text` | str | | Etiqueta junto a un `checkbox`, o texto del botón de un `file`. |
| `accept` | str | | `file`: tipos admitidos, como en HTML (`audio/*,.mp3`). |
| `multiple` | bool | | `file`: permite elegir varios; el evento lleva una lista. |
| `persist` | bool | | Recuerda el valor entre sesiones (ver «Recordar entre sesiones»). |

**`type=file`**: el estado `id` guarda el nombre del archivo (sirve para `bind`). El evento depende de dónde corre el programa: con `Ui.on(id, fn)` (programa dentro de la página, Spork/JS) llega el objeto `File` del navegador, listo para leer; un programa de fuera (C, Python, Go…) recibe `{"v": {"name", "size", "type", "path"}}` (`path` solo si la ventana lo conoce).

### `textarea`
Texto de varias líneas. Crea el estado `id`. Evento: `{"v": "texto"}`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Estado y evento. |
| `value` | str | | Texto inicial. |
| `rows` | num | | Líneas visibles. |
| `placeholder` | str | | Texto de ayuda. |
| `disabled` | bool | | Desactivado. |
| `live` | bool | | Avisa en cada tecla (por defecto solo al terminar). |
| `persist` | bool | | Recuerda el valor entre sesiones (ver «Recordar entre sesiones»). |

### `select`
Lista desplegable. Crea el estado `id`. Evento: `{"v": "valor"}`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Estado y evento. |
| `options` | opts | sí | `"valor=Texto\|valor=Texto"`; sin `=` el valor es el texto. |
| `value` | str | | Opción inicial (por defecto la primera). |
| `disabled` | bool | | Desactivado. |
| `persist` | bool | | Recuerda el valor entre sesiones (ver «Recordar entre sesiones»). |

### `progress`
Barra de progreso que **lee** un estado.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `bind` | str | sí | Clave del estado que muestra. |
| `min` | num | | Valor que equivale a 0 % (por defecto 0). |
| `max` | num | | Valor que equivale a 100 % (por defecto 100). |

### `canvas`
Lienzo para dibujar a mano (con `ui_eval`, o directamente en la página). Puede avisar de ratón, rueda, archivos soltados y teclas.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Identificador del `<canvas>`. |
| `width` | num | | Ancho en píxeles (por defecto 300). Sin efecto con `fill`. |
| `height` | num | | Alto en píxeles (por defecto 150). |
| `fill` | bool | | Ocupa todo el ancho y ajusta su resolución a la pantalla (nítido en HiDPI) al cambiar de tamaño. |
| `events` | str | | Eventos que manda, separados por espacios: `mouse hover wheel drop key resize`. |

Eventos (`id` del canvas + sufijo):

| Cuándo | Evento | Datos (`v`) |
|---|---|---|
| Pulsar / soltar (`mouse`) | `id:down` / `id:up` | `{x, y, w, h, b, shift, ctrl, alt}` (px CSS) |
| Arrastrar (`mouse`); también sin pulsar con `hover` | `id:move` | lo mismo + `down` |
| Rueda (`wheel`); la página no se desplaza | `id:wheel` | lo mismo + `dx, dy` |
| Soltar archivos encima (`drop`) | `id:drop` | lista, como en `input type=file` |
| Tecla con el canvas enfocado (`key`) | `id:key` | `{key, code, shift, ctrl, alt}` |
| Cambio de tamaño con `fill` (`resize`) | `id:resize` | `{w, h, dpr}` |

Con `mouse` el ratón queda capturado mientras arrastras, aunque salgas del canvas. `hover` manda muchos eventos: úsalo solo si el programa corre en la página o los necesita de verdad.

### `img`
Imagen.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `src` | str | sí | Ruta o URL (dentro de un `.wsk`, `assets/…`). |
| `alt` | str | | Texto alternativo. |
| `width` | num | | Ancho en píxeles. |
| `height` | num | | Alto en píxeles. |

### `alert` — *añadido (no es HTML)*
Aviso con color. Mismos `text`, `bind` y `dec` que `p`, más `variant`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `text` | str | | Contenido o plantilla con `{}`. |
| `bind` | str | | Estado que muestra. |
| `dec` | num | | Decimales. |
| `variant` | success / warning / error | | Color. |

### `plot` — *añadido (no es HTML)*
Gráfica de líneas. Se llena desde el programa con `Ui.plot(id, [..])` y `Ui.push(id, v)`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Identificador de la gráfica. |
| `height` | num | | Alto en píxeles (por defecto 160). |
| `ymin` | num | | Mínimo del eje Y. Si `ymin` y `ymax` no se indican o son iguales, autoescala. |
| `ymax` | num | | Máximo del eje Y. |
| `points` | num | | Puntos que se conservan (por defecto 512). |

### `html` — *añadido (no es HTML)*
Escape: HTML propio del desarrollador, tal cual.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `html` | str | | Código HTML. |
| `text` | str | | Alternativa a `html`. |

### `list` — *añadido (no es HTML)*
Repite sus hijos (la **plantilla**) por cada elemento de una lista guardada en un estado. El programa solo cambia la lista: `Ui.set("pistas", [{nombre: "a.mp3", bpm: 124}, …])`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Identificador; prefijo de los eventos de la plantilla. |
| `bind` | str | sí | Estado que contiene la lista. |
| `empty` | str | | Texto que se muestra si la lista está vacía. |
| `dir` | col / row | | `col` (por defecto) apila los elementos; `row` los pone en fila. |
| `persist` | bool | | Recuerda la lista (el estado `bind`) entre sesiones. |

- En los textos de la plantilla, `{campo}` es `elemento.campo` (también `{a.b}`), `{}` es el elemento entero (para listas de textos o números) y `{#}` es el número de orden (1, 2…).
- Un botón de la plantilla con `id="quitar"` manda el evento `lista:quitar` con `{i, item}`: posición (desde 0) y elemento.
- Los `id` de la plantilla son locales: pueden repetirse en otras partes de la ventana.
- Dentro de la plantilla valen texto, botones, `img`, `progress`, `alert` y contenedores, pero no campos (`input`, `select`, `textarea`), `canvas`, `plot` ni otra `list`.
- Para que se redibuje hay que dar una lista **nueva** a `Ui.set` (en JS, no modificar la misma).

```js
{ t: "list", id: "pistas", bind: "pistas", empty: "Sin pistas", c: [
  { t: "row", align: "start", c: [
    { t: "span", text: "{#}. {nombre}", grow: 1 }, { t: "span", text: "{bpm} BPM" },
    { t: "button", id: "quitar", text: "✕", variant: "text" } ] } ] }
```

### `dialog`
Ventana modal encima de todo. Se abre y se cierra con su estado `show`. Esc o un clic fuera la cierran (pone el estado a `false` y, si tiene `id`, manda `id:close`).

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `show` | str | sí | Estado que la abre (`true`) y la cierra (`false`). |
| `text` | str | | Título. |

Para preguntas sueltas no hace falta un `dialog`: usa `Ui.ask` (ver «Desde el programa»).

### `shortcut` — *añadido (no es HTML)*
Atajo de teclado. No se ve. Si `emit` es el `id` de un botón, el atajo pulsa el botón (así un conmutador cambia de estado); si no, manda el evento `emit`.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `keys` | str | sí | Teclas: `Space`, `Ctrl+S`, `Shift+ArrowLeft`, `F5`… Varias separadas por comas. `Ctrl` vale también para Cmd en Mac. |
| `emit` | str | sí | Evento que manda (o botón que pulsa). |

- Nombres: una letra o cifra, `F1`…`F12`, `Space`, `Enter`, `Escape`/`Esc`, `Tab`, `Backspace`, `Delete`/`Supr`, `Insert`, `Home`, `End`, `PageUp`, `PageDown`, `ArrowLeft`/`Left` (y `Right`, `Up`, `Down`).
- Mientras se escribe en un campo de texto, las teclas sueltas son del campo; las combinaciones con `Ctrl` o `Alt` sí actúan.
- Al mantener pulsada una tecla solo se repiten las flechas.

### `tabs` — *añadido (no es HTML)*
Pestañas. Sus hijos son `tab`; el estado con el `id` de `tabs` guarda la pestaña activa (su `value`, o su texto si no tiene). El programa cambia de pestaña con `Ui.set("vista", "ajustes")` y recibe el evento `vista` cuando el usuario la cambia.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Estado y evento de la pestaña activa. |
| `value` | str | | Pestaña abierta al empezar (por defecto, la primera). |
| `persist` | bool | | Recuerda la última pestaña abierta. |

```js
{ t: "tabs", id: "vista", c: [
  { t: "tab", text: "Mezcla", c: [ … ] },
  { t: "tab", text: "Ajustes", value: "ajustes", c: [ … ] } ] }
```

### `tab` — *añadido (no es HTML)*
Una pestaña; solo va dentro de `tabs`. Sus hijos son el contenido. Con `show` se oculta la pestaña entera.

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `text` | str | sí | Título de la pestaña. |
| `value` | str | | Valor que toma el estado al abrirla (por defecto, `text`). |

### `table`
Tabla de datos: cada fila es un elemento de la lista guardada en `bind` (como `list`). Un clic en una fila manda `id:row` con `{i, item}` (`i` = posición en la lista original, aunque esté ordenada).

| Atributo | Tipo | Obl. | Descripción |
|---|---|---|---|
| `id` | str | sí | Identificador; el clic llega como `id:row`. |
| `bind` | str | sí | Estado con la lista de filas (objetos). |
| `cols` | opts | sí | Columnas `"campo=Título\|campo=Título"` (como `options` de `select`); `campo` puede ser `a.b`. |
| `sort` | bool | | Ordenar al pulsar una cabecera (otra vez: al revés). Números como números y textos con «2 < 10». |
| `striped` | bool | | Filas alternas sombreadas. |
| `empty` | str | | Texto si no hay filas. |
| `persist` | bool | | Recuerda las filas (el estado `bind`) entre sesiones. |

```js
{ t: "table", id: "tabla", bind: "pistas", cols: "nombre=Pista|bpm=BPM|dur=Duración", sort: true }
```

## Desde el programa

| Acción | Efecto |
|---|---|
| `Ui.set(clave, valor)` | Cambia un estado; los widgets enlazados se actualizan. No genera evento de vuelta. |
| `Ui.plot(id, [..])` | Sustituye los datos de una gráfica. |
| `Ui.push(id, v)` | Añade un valor (o una lista) a una gráfica; se desplaza. |
| `Ui.every(nombre, ms)` | Temporizador en la página: cada `ms` llega al programa el evento `nombre` (sin datos), sin bloquear el programa. Mínimo 10 ms. |
| `Ui.cancel(nombre)` | Para ese temporizador. |
| `Ui.theme("dark"/"light")` | Cambia el tema en marcha (sin argumento devuelve el actual). |
| `Ui.toast(texto, variante, ms)` | Aviso pasajero abajo a la derecha; `variante` = `success` / `warning` / `error` (opcional); dura `ms` (por defecto 2500). |
| `Ui.ask(nombre, texto, opciones)` | Pregunta modal; al contestar llega el evento `nombre` con `true`/`false`. Opciones: `{yes: "Sí", no: "No"}` (`no: false` = un solo botón, como un aviso), `{input: "texto inicial", placeholder}` → el evento lleva el texto escrito o `null`. Enter acepta y Esc cancela. |
| `Ui.persist(clave)` | Recuerda ese estado entre sesiones (ver «Recordar entre sesiones»); si había algo guardado, sustituye al valor actual. Llamado junto a `Ui.build` (antes o justo después), ya está cargado en `ui:ready`. |
| `Ui.keys({"Space": "play", …})` | Añade atajos en marcha; lo mismo que `shortcut`. |
| `Ui.attr(id, atributo, valor)` | Cambia un widget ya pintado: `text`, `disabled`, `title`, `hidden`, `class` (`"+clase -otra"`), `style`. |

En C: `ui_set_num`, `ui_set_str`, `ui_set_bool`, `ui_plot_data`, `ui_plot_push`, `ui_every`, `ui_cancel`, `ui_eval` y `ui_close` (se pueden llamar desde otros hilos). En Python `ui.every`/`ui.cancel`; en JS/TS `ui.every`/`ui.cancel`; en PHP `Ui::every`/`Ui::cancel`.

Para animaciones (barridos, relojes, simulaciones) usa `every`: en Python, Bun y PHP el bucle de la ventana bloquea el hilo y un `setInterval`/`sleep` del programa no correría.

## Convención por lenguaje

Los nombres de etiquetas y atributos son **los mismos**; solo cambia cómo se escribe cada llamada.

| Lenguaje | Estado | Ejemplo |
|---|---|---|
| C | hecho | `ui_tag("input", "id=freq type=range min=430 max=440", NULL);` |
| Python | hecho | `ui.tag("input", id="freq", type="range", min=430, max=440)` (o el atajo `ui.slider("freq", 430, 440)`; `class_` en vez de `class`) |
| PHP | hecho | `Ui::input(['id' => 'freq', 'type' => 'range', 'min' => 430, 'max' => 440]);` (o `Ui::slider('freq', 430, 440)`; `Ui::plotData`, `Ui::push`) |
| JS / TS | hecho | `ui.input({ id: "freq", type: "range", min: 430, max: 440 })` (o el atajo `ui.slider("freq", 430, 440)`; `ui.plotData`, `ui.push`) |
| Go | hecho | `ui.Input(ui.A{"id": "freq", "type": "range", "min": 430, "max": 440})` (o el atajo `ui.Slider("freq", 430, 440, 433.9, 0.1)`; `ui.On`, `ui.OnClick`, `ui.PlotData`, `ui.Push`) |
| Julia | hecho | `tag("input"; id = "freq", type = "range", min = 430, max = 440)` (o `slider("freq", 430, 440; value = 433.9)`; `bind_text` en vez de `bind`, `run_ui`/`eval_js`/`close_window` para no chocar con Base; `class_`)  |
| Spork | hecho | `slider "freq", 430, 440, value: 433.9, step: 0.1` dentro de `window "T", 520, 680 { … }` (ver «Spork») |
| V | hecho | `u.tag('input', 'id=freq type=range min=430 max=440', '')` (o el atajo `u.slider('freq', 430, 440, 433.9)`; contenedores `u.row()` … `u.end()`) |

Las llamadas con atajos (`ui_slider`, `ui_button`…) de C son azúcar sobre estas mismas etiquetas.

## Spork (`window`)

Spork es el único lenguaje donde el programa corre **dentro de la página** (se compila a JS del navegador, igual que `app`/`page`), así que no hay `spkui_emit`: los eventos llegan por `ui.on(id, fn)`. Un bloque `window` describe la ventana con los mismos nombres que esta tabla; el resto del fichero es Spork normal.

```
import "web"

window "Contador", 360, 260 {            # título, ancho, alto  (+ theme: "dark", primary: "#7c3aed")
  h1 "Contador"
  bind "n", "Valor: {}"                  # argumentos posicionales como en la tabla de arriba
  row {
    button "mas", "+1"
    button "reset", "Reset", variant: "outlined"     # el resto, con nombre: valor
  }
  state "n", 0                           # estado inicial que no es de ningún widget
}

ui.on("mas",   fn() { ui.set("n", ui.get("n") + 1) })
ui.on("reset", fn() { ui.set("n", 0) })
```

- Cada línea del bloque es `etiqueta arg1, arg2, nombre: valor [{ hijos }]`. Solo valores literales (texto, número, `true`/`false`/`nil`): la lógica va fuera, con `ui.set` / `ui.on`.
- Posicionales por etiqueta: `h1/h2/h3/p/span (texto)` · `bind (clave, formato)` · `button (id, texto)` · `slider (id, min, max)` · `input (id, placeholder)` · `checkbox (id, texto)` · `select (id, opciones)` · `progress (clave, min, max)` · `alert (texto)` · `plot (id)` · `canvas (id, ancho, alto)` · `html (código)` · `tag ("etiqueta", texto)`. Contenedores: `div`, `row`, `col`, `card`.
- `ui` ofrece: `on(id, fn)` (`"*"` recibe `(id, v)` del resto; `"ui:ready"` = ventana construida) · `set` · `get` · `every(nombre, ms)` · `cancel(nombre)` · `plot_data(id, lista)` · `push(id, v)`.
- Una etiqueta mal escrita, un valor que no es literal o unos hijos donde no caben dan error de compilación con la línea y, si procede, «¿quisiste decir…?». Los atributos mal escritos los avisa `ui.js` en la consola, como en los demás lenguajes.
- El tamaño de ventana de spkui sale de la cabecera (`window "T", ancho, alto`); un `# @windowW` / `# @windowH` solo vale si la cabecera no lo da.
- Ejemplos: `ui/spork/ui_contador.spk`, `ui/spork/ui_frecuencias.spk`. Código: `src/core/window.ts`.
