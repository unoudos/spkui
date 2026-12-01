// spkui.ui — ventanas con widgets desde V, sin escribir HTML. Misma capa que spkui_ui.h (C), spkui.ui (Python),
// spkui/ui (JS/TS) y Spkui\Ui (PHP): los nombres de etiquetas y atributos son los de HTML (ver UI.md).
//
//	lib := spkui.load('')!
//	mut u := spkui.new_ui(lib, 'Contador', 360, 260)
//	u.h1('Contador')
//	u.bind('n', 'Valor: {}', -1)
//	u.row()
//	u.button('mas', '+1')
//	u.button_v('reset', 'Reset', 'outlined')
//	u.end()
//	u.state_num('n', 0)
//	u.on(on_event, app) // fn on_event(id string, data string, user voidptr)
//	u.run()!
//
// Contenedores: u.row() … u.end()  (también col, card, div, y u.open('row', 'class=mi-clase')). run() cierra los que queden.
// Forma genérica con los nombres de HTML:  u.tag('input', 'id=freq type=range min=430 max=440 step=0.1', '')
//   attrs = pares clave=valor separados por espacios; valores con espacios entre comillas: placeholder="Tu nombre".
// Eventos: nombre = id del widget; datos = {"v": valor} → ui_num(data), ui_str(data), ui_bool(data). 'ui:ready' = ventana construida.
// Un atributo mal escrito se avisa por stderr al abrir la ventana ("[spkui-ui] warn: … ¿Quisiste decir "step"?").
module spkui

import strings

// Manejador de eventos de la capa: id = id del widget; data = JSON como texto.
pub type UiFn = fn (id string, data string, user voidptr)

pub struct Ui {
mut:
	lib      &Lib = unsafe { nil }
	tree     strings.Builder
	state    strings.Builder
	depth    int
	nc       []bool = []bool{len: 33}
	sc       bool
	title    string
	w        u32
	h        u32
	flags    u32
	theme    string = 'light'
	primary  string
	cb       UiFn = unsafe { nil }
	cb_user  voidptr
}

// new_ui empieza una ventana nueva sobre la librería cargada.
pub fn new_ui(lib &Lib, title string, width int, height int) &Ui {
	return &Ui{
		lib:   unsafe { lib }
		tree:  strings.new_builder(512)
		state: strings.new_builder(64)
		title: title
		w:     if width > 0 { u32(width) } else { u32(480) }
		h:     if height > 0 { u32(height) } else { u32(360) }
	}
}

pub fn (mut u Ui) set_theme(theme string, primary string) {
	u.theme = theme
	u.primary = primary
}

pub fn (mut u Ui) set_flags(flags u32) {
	u.flags = flags
}

// ── JSON ─────────────────────────────────────────────────────────────────────────────────────────
fn jstr(s string) string {
	mut sb := strings.new_builder(s.len + 2)
	sb.write_string('"')
	for i in 0 .. s.len {
		c := s[i]
		if c == 34 {
			sb.write_string('\\"')
		} else if c == 92 {
			sb.write_string('\\\\')
		} else if c == 10 {
			sb.write_string('\\n')
		} else if c == 13 {
			sb.write_string('\\r')
		} else if c == 9 {
			sb.write_string('\\t')
		} else if c < 32 || c == 60 || c == 62 || c == 38 { // control, < > & (para ir dentro de <script>)
			sb.write_string('\\u${int(c):04x}')
		} else {
			sb.write_u8(c)
		}
	}
	sb.write_string('"')
	return sb.str()
}

fn jnum(v f64) string {
	if v != v || v > 1e300 || v < -1e300 {
		return '0'
	}
	return '${v}'
}

fn (mut u Ui) begin(typ string) {
	if u.nc[u.depth] {
		u.tree.write_string(',')
	}
	u.nc[u.depth] = true
	u.tree.write_string('{"t":${jstr(typ)}')
}

fn (mut u Ui) ks(k string, v string) {
	u.tree.write_string(',"${k}":${jstr(v)}')
}

fn (mut u Ui) kn(k string, v f64) {
	u.tree.write_string(',"${k}":${jnum(v)}')
}

fn (mut u Ui) kb(k string, v bool) {
	u.tree.write_string(',"${k}":${v}')
}

fn (mut u Ui) leaf_end() {
	u.tree.write_string('}')
}

fn is_sp(c u8) bool {
	return c == 32 || c == 9 || c == 10
}

fn valid_key(k string) bool {
	for i in 0 .. k.len {
		c := k[i]
		valida := (c >= 97 && c <= 122) || (c >= 65 && c <= 90) || (c >= 48 && c <= 57) || c == 95 || c == 45
		if !valida {
			return false
		}
	}
	return true
}

// attrs: "k=v k2=\"v 2\" flag" → pares del árbol; un atributo sin valor es true.
fn (mut u Ui) attrs(a string) {
	mut i := 0
	for i < a.len {
		for i < a.len && is_sp(a[i]) {
			i++
		}
		if i >= a.len {
			break
		}
		ks := i
		for i < a.len && a[i] != 61 && !is_sp(a[i]) {
			i++
		}
		k := a[ks..i]
		mut v := 'true'
		if i < a.len && a[i] == 61 {
			i++
			if i < a.len && (a[i] == 34 || a[i] == 39) {
				q := a[i]
				i++
				vs := i
				for i < a.len && a[i] != q {
					i++
				}
				v = a[vs..i]
				if i < a.len {
					i++
				}
			} else {
				vs := i
				for i < a.len && !is_sp(a[i]) {
					i++
				}
				v = a[vs..i]
			}
		}
		if k == '' || k == 't' || k == 'c' || !valid_key(k) {
			eprintln('[spkui-ui] atributo ignorado: nombre vacío, reservado o no válido "${k}"')
			continue
		}
		u.ks(k, v)
	}
}

// ── contenedores ─────────────────────────────────────────────────────────────────────────────────
// open abre un contenedor (div, row, col, card) con atributos; se cierra con end().
pub fn (mut u Ui) open(tag string, attrs string) {
	u.begin(tag)
	u.attrs(attrs)
	u.tree.write_string(',"c":[')
	if u.depth + 1 < 32 {
		u.depth++
		u.nc[u.depth] = false
	}
}

pub fn (mut u Ui) div() {
	u.open('div', '')
}

pub fn (mut u Ui) row() {
	u.open('row', '')
}

pub fn (mut u Ui) col() {
	u.open('col', '')
}

pub fn (mut u Ui) card() {
	u.open('card', '')
}

pub fn (mut u Ui) end() {
	if u.depth > 0 {
		u.tree.write_string(']}')
		u.depth--
	}
}

// ── texto ────────────────────────────────────────────────────────────────────────────────────────
// tag: forma genérica con los nombres de HTML (cualquier etiqueta de UI.md). text = contenido ('' = sin texto).
pub fn (mut u Ui) tag(name string, attrs string, text string) {
	u.begin(name)
	u.attrs(attrs)
	if text != '' {
		u.ks('text', text)
	}
	u.leaf_end()
}

pub fn (mut u Ui) h1(text string) {
	u.tag('h1', '', text)
}

pub fn (mut u Ui) h2(text string) {
	u.tag('h2', '', text)
}

pub fn (mut u Ui) h3(text string) {
	u.tag('h3', '', text)
}

pub fn (mut u Ui) p(text string) {
	u.tag('p', '', text)
}

pub fn (mut u Ui) hr() {
	u.tag('hr', '', '')
}

// bind: texto que lee el estado `key`; en fmt, {} es el valor; dec = decimales (-1 = tal cual).
pub fn (mut u Ui) bind(key string, fmt string, dec int) {
	u.begin('p')
	u.ks('bind', key)
	u.ks('text', fmt)
	if dec >= 0 {
		u.kn('dec', f64(dec))
	}
	u.leaf_end()
}

// ── controles ────────────────────────────────────────────────────────────────────────────────────
pub fn (mut u Ui) button(id string, text string) {
	u.button_v(id, text, '')
}

// variant: filled | outlined | text | danger ('' = por defecto)
pub fn (mut u Ui) button_v(id string, text string, variant string) {
	u.begin('button')
	u.ks('id', id)
	u.ks('text', text)
	if variant != '' {
		u.ks('variant', variant)
	}
	u.leaf_end()
}

// slider: <input type=range>; step 0 = continuo; live: avisa mientras arrastras.
pub fn (mut u Ui) slider_ex(id string, min f64, max f64, step f64, value f64, live bool) {
	u.begin('input')
	u.ks('id', id)
	u.ks('type', 'range')
	u.kn('min', min)
	u.kn('max', max)
	if step > 0 {
		u.kn('step', step)
	}
	u.kn('value', value)
	u.kb('live', live)
	u.leaf_end()
}

pub fn (mut u Ui) slider(id string, min f64, max f64, value f64) {
	u.slider_ex(id, min, max, 0, value, true)
}

pub fn (mut u Ui) input(id string, placeholder string, value string) {
	u.begin('input')
	u.ks('id', id)
	u.ks('type', 'text')
	if placeholder != '' {
		u.ks('placeholder', placeholder)
	}
	u.ks('value', value)
	u.leaf_end()
}

pub fn (mut u Ui) checkbox(id string, text string, checked bool) {
	u.begin('input')
	u.ks('id', id)
	u.ks('type', 'checkbox')
	if text != '' {
		u.ks('text', text)
	}
	u.kb('checked', checked)
	u.leaf_end()
}

// select: options = "a=Uno|b=Dos|c=Tres" (valor=texto; sin "=" el valor es el texto).
pub fn (mut u Ui) select_(id string, options string, selected string) {
	u.begin('select')
	u.ks('id', id)
	u.ks('options', options)
	if selected != '' {
		u.ks('value', selected)
	}
	u.leaf_end()
}

pub fn (mut u Ui) progress(key string, min f64, max f64) {
	u.begin('progress')
	u.ks('bind', key)
	u.kn('min', min)
	u.kn('max', max)
	u.leaf_end()
}

// alert: variant = success | warning | error ('' = neutro).
pub fn (mut u Ui) alert(text string, variant string) {
	u.begin('alert')
	if variant != '' {
		u.ks('variant', variant)
	}
	u.ks('text', text)
	u.leaf_end()
}

// plot: gráfica de líneas; ymin == ymax → autoescala; points = puntos que se conservan.
pub fn (mut u Ui) plot(id string, height int, ymin f64, ymax f64, points int) {
	u.begin('plot')
	u.ks('id', id)
	u.kn('height', if height > 0 { f64(height) } else { 160 })
	u.kn('ymin', ymin)
	u.kn('ymax', ymax)
	u.kn('points', if points > 0 { f64(points) } else { 512 })
	u.leaf_end()
}

pub fn (mut u Ui) canvas(id string, width int, height int) {
	u.begin('canvas')
	u.ks('id', id)
	u.kn('width', f64(width))
	u.kn('height', f64(height))
	u.leaf_end()
}

// html: escape, HTML propio tal cual.
pub fn (mut u Ui) html(code string) {
	u.begin('html')
	u.ks('html', code)
	u.leaf_end()
}

// ── estado inicial (el que no es de ningún widget) ───────────────────────────────────────────────
fn (mut u Ui) st(key string) {
	if u.sc {
		u.state.write_string(',')
	}
	u.sc = true
	u.state.write_string('${jstr(key)}:')
}

pub fn (mut u Ui) state_num(key string, v f64) {
	u.st(key)
	u.state.write_string(jnum(v))
}

pub fn (mut u Ui) state_str(key string, v string) {
	u.st(key)
	u.state.write_string(jstr(v))
}

pub fn (mut u Ui) state_bool(key string, v bool) {
	u.st(key)
	u.state.write_string('${v}')
}

// on registra el manejador de eventos (se llama en el hilo de la ventana, dentro de run()).
pub fn (mut u Ui) on(f UiFn, user voidptr) {
	u.cb = f
	u.cb_user = user
}

// ── lectura de los datos de un evento ({"v": ...}) ───────────────────────────────────────────────
fn raw_v(data string) string {
	i := data.index('"v":') or { return '' }
	return data[i + 4..].trim_space()
}

pub fn ui_num(data string) f64 {
	r := raw_v(data)
	mut j := 0
	for j < r.len && (r[j] == 43 || r[j] == 45 || r[j] == 46 || r[j] == 101 || r[j] == 69 || (r[j] >= 48 && r[j] <= 57)) {
		j++
	}
	return r[..j].f64()
}

pub fn ui_bool(data string) bool {
	return raw_v(data).starts_with('true')
}

pub fn ui_str(data string) string {
	r := raw_v(data)
	if r.len == 0 || r[0] != 34 {
		return ''
	}
	mut sb := strings.new_builder(r.len)
	mut i := 1
	for i < r.len && r[i] != 34 {
		if r[i] == 92 && i + 1 < r.len {
			i++
			c := r[i]
			if c == 110 {
				sb.write_u8(10)
			} else if c == 116 {
				sb.write_u8(9)
			} else if c == 114 {
				sb.write_u8(13)
			} else {
				sb.write_u8(c)
			}
		} else {
			sb.write_u8(r[i])
		}
		i++
	}
	return sb.str()
}

// ── ejecución ────────────────────────────────────────────────────────────────────────────────────
// Los avisos del validador de ui.js (ui:error / ui:warn) salen por stderr; el resto va al manejador de on().
fn ui_tramp(name string, data string, user voidptr) {
	u := unsafe { &Ui(user) }
	if name.starts_with('ui:') && name != 'ui:ready' {
		eprintln('[spkui-ui] ${name[3..]}: ${ui_str(data)}')
		return
	}
	if !isnil(u.cb) {
		u.cb(name, data, u.cb_user)
	}
}

// page devuelve el HTML de la ventana (para depurar). Necesita ui.js junto a la página o servido por la DLL.
pub fn (mut u Ui) page() string {
	for u.depth > 0 {
		u.end()
	}
	mut sb := strings.new_builder(1024)
	sb.write_string('<!doctype html><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1">')
	sb.write_string('<link rel=stylesheet href="spork.min.css"><body><div id=app></div>')
	sb.write_string('<script src="spork.min.js"></script><script src="ui.js"></script><script>Ui.build({"theme":${jstr(u.theme)}')
	sb.write_string(',"primary":${jstr(u.primary)},"state":{')
	sb.write_string(u.state.str())
	sb.write_string('},"c":[')
	sb.write_string(u.tree.str())
	sb.write_string(']});</script>')
	return sb.str()
}

// run arma la página y abre la ventana (hilo principal; bloquea hasta cerrarla). Devuelve el código de salida.
pub fn (mut u Ui) run() !int {
	html := u.page()
	u.lib.on_message(ui_tramp, voidptr(u))
	return u.lib.run(html, Options{
		title:  u.title
		width:  u.w
		height: u.h
		flags:  u.flags
	})
}

// ── cambios en la ventana abierta (desde el manejador o desde otro hilo) ─────────────────────────
pub fn (u &Ui) eval(js string) int {
	return u.lib.eval(js)
}

pub fn (u &Ui) close() int {
	return u.lib.close()
}

pub fn (u &Ui) set_num(key string, v f64) int {
	return u.lib.eval('Ui.set(${jstr(key)},${jnum(v)})')
}

pub fn (u &Ui) set_str(key string, v string) int {
	return u.lib.eval('Ui.set(${jstr(key)},${jstr(v)})')
}

pub fn (u &Ui) set_bool(key string, v bool) int {
	return u.lib.eval('Ui.set(${jstr(key)},${v})')
}

fn (u &Ui) plot_call(fn_name string, id string, d []f64) int {
	mut sb := strings.new_builder(d.len * 8 + 64)
	sb.write_string('Ui.${fn_name}(${jstr(id)},[')
	for i, x in d {
		if i > 0 {
			sb.write_string(',')
		}
		sb.write_string(jnum(x))
	}
	sb.write_string('])')
	return u.lib.eval(sb.str())
}

// plot_data sustituye los datos de una gráfica; plot_push añade valores (la gráfica se desplaza).
pub fn (u &Ui) plot_data(id string, d []f64) int {
	return u.plot_call('plot', id, d)
}

pub fn (u &Ui) plot_push(id string, d []f64) int {
	return u.plot_call('push', id, d)
}

// every: temporizador en la página; cada `ms` llega a tu manejador el evento `name` (sin datos). cancel lo para.
pub fn (u &Ui) every(name string, ms int) int {
	return u.lib.eval('Ui.every(${jstr(name)},${ms})')
}

pub fn (u &Ui) cancel(name string) int {
	return u.lib.eval('Ui.cancel(${jstr(name)})')
}
