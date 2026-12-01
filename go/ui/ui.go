// Package ui: ventanas con widgets desde Go, sin escribir HTML (misma capa que spkui_ui.h de C, spkui.ui de
// Python, etc.). Se apoya en el paquete spkui (WebView nativo) y en el ui.js que lleva la propia librería.
//
//	ui.Window("Contador", 360, 260)
//	ui.H1("Contador")
//	ui.Bind("n", "Valor: {}")
//	ui.Row(func() {
//		ui.Button("mas", "+1")
//		ui.ButtonA("reset", "Reset", ui.A{"variant": "outlined"})
//	})
//	ui.State("n", 0)
//
//	n := 0
//	ui.OnClick("mas", func() { n++; ui.Set("n", n) })
//	ui.OnClick("reset", func() { n = 0; ui.Set("n", n) })
//
//	ui.Run() // bloquea hasta cerrar la ventana (goroutine principal)
//
// Los nombres de etiquetas y atributos son los de HTML; ver UI.md. Forma genérica:
//
//	ui.Tag("input", "", ui.A{"id": "freq", "type": "range", "min": 430, "max": 440})
//
// Contenedores: ui.Row(func(){…}), ui.Col, ui.Card, ui.Box("div", func(){…}); con atributos: ui.RowA(ui.A{…}, func(){…}).
//
// Eventos: ui.On("freq", func(v any){…}) para sliders/inputs/selects/checkbox (v: float64, string o bool);
// ui.OnClick("id", func(){…}) para botones; ui.OnAny(func(id string, v any){…}) para los demás;
// ui.OnReady(func(){…}) = ventana construida (carga aquí los datos).
// Un atributo mal escrito se avisa por stderr al abrir la ventana ("[spkui-ui] warn: … ¿quisiste decir "step"?").
package ui

import (
	"bytes"
	"encoding/json"
	"fmt"
	"math"
	"os"
	"strings"
	"unicode/utf16"

	spkui "github.com/unoudos/spkui/go"
)

// Flags de la ventana (los mismos que spkui).
const (
	Devtools    = spkui.Devtools
	Frameless   = spkui.Frameless
	AlwaysOnTop = spkui.AlwaysOnTop
	NoDmabuf    = spkui.NoDmabuf
)

// A son los atributos de un widget (nombres de HTML). Un valor nil se omite; "class_" se escribe "class_" o "class".
type A map[string]any

const maxDepth = 32

type ctx struct {
	title    string
	w, h     uint32
	flags    uint32
	theme    string
	primary  string
	root     []any
	stack    []*[]any
	state    map[string]any
	handlers map[string]func(v any, hasV bool)
}

var g = newCtx()

func newCtx() *ctx {
	c := &ctx{title: "spkui", w: 480, h: 360, theme: "light", state: map[string]any{},
		handlers: map[string]func(any, bool){}}
	c.stack = []*[]any{&c.root}
	return c
}

// Window empieza una ventana nueva (descarta lo anterior; los On ya registrados se conservan).
func Window(title string, width, height int) {
	h := g.handlers
	g = newCtx()
	g.handlers = h
	g.title, g.w, g.h = title, uint32(width), uint32(height)
}

// Theme: "light" | "dark" y, opcional, color primario ("#7c3aed").
func Theme(name, primary string) { g.theme, g.primary = name, primary }

// Flags: Devtools | Frameless | AlwaysOnTop | NoDmabuf.
func Flags(f uint32) { g.flags = f }

// --- árbol ---

func clean(v any) any {
	switch x := v.(type) {
	case float64:
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return 0
		}
	case float32:
		if math.IsNaN(float64(x)) || math.IsInf(float64(x), 0) {
			return 0
		}
	}
	return v
}

func validName(k string) bool {
	if k == "" || k == "t" || k == "c" {
		return false
	}
	for _, r := range k {
		if !(r == '_' || r == '-' || r >= '0' && r <= '9' || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z') {
			return false
		}
	}
	return true
}

func node(tag, text string, a A) map[string]any {
	n := map[string]any{}
	for k, v := range a {
		if len(k) > 1 && strings.HasSuffix(k, "_") {
			k = k[:len(k)-1]
		}
		if !validName(k) {
			fmt.Fprintf(os.Stderr, "[spkui-ui] atributo ignorado: nombre no válido %q\n", k)
			continue
		}
		if v == nil {
			continue
		}
		n[k] = clean(v)
	}
	n["t"] = tag
	if text != "" {
		n["text"] = text
	}
	top := g.stack[len(g.stack)-1]
	*top = append(*top, n)
	return n
}

// Tag añade cualquier etiqueta de UI.md (forma genérica).
func Tag(name, text string, a A) { node(name, text, a) }

// Box abre un contenedor genérico; fn añade sus hijos.
func Box(tag string, a A, fn func()) {
	n := node(tag, "", a)
	kids := []any{}
	if fn != nil {
		if len(g.stack) >= maxDepth {
			panic("spkui/ui: demasiados contenedores anidados")
		}
		g.stack = append(g.stack, &kids)
		func() {
			defer func() { g.stack = g.stack[:len(g.stack)-1] }()
			fn()
		}()
	}
	n["c"] = kids
}

func Row(fn func())        { Box("row", nil, fn) }
func Col(fn func())        { Box("col", nil, fn) }
func Card(fn func())       { Box("card", nil, fn) }
func Div(fn func())        { Box("div", nil, fn) }
func RowA(a A, fn func())  { Box("row", a, fn) }
func ColA(a A, fn func())  { Box("col", a, fn) }
func CardA(a A, fn func()) { Box("card", a, fn) }
func DivA(a A, fn func())  { Box("div", a, fn) }

// texto
func H1(text string)   { node("h1", text, nil) }
func H2(text string)   { node("h2", text, nil) }
func H3(text string)   { node("h3", text, nil) }
func P(text string)    { node("p", text, nil) }
func Span(text string) { node("span", text, nil) }
func Hr()              { node("hr", "", nil) }

// Bind: texto que lee el estado key; en fmt, {} es el valor.
func Bind(key, format string) { node("p", format, A{"bind": key}) }

// BindDec: como Bind con dec decimales.
func BindDec(key, format string, dec int) { node("p", format, A{"bind": key, "dec": dec}) }

// controles
func Button(id, text string)       { node("button", text, A{"id": id}) }
func ButtonA(id, text string, a A) { node("button", text, merge(A{"id": id}, a)) }

func merge(base, extra A) A {
	for k, v := range extra {
		base[k] = v
	}
	return base
}

// Slider: <input type=range>; step 0 = el de por defecto.
func Slider(id string, min, max, value, step float64) {
	a := A{"id": id, "type": "range", "min": min, "max": max, "value": value, "live": true}
	if step != 0 {
		a["step"] = step
	}
	node("input", "", a)
}

// Input: <input> genérico (texto, number, etc.): ui.Input(ui.A{"id": "nombre", "placeholder": "…"}).
func Input(a A) { node("input", "", a) }

func Checkbox(id, text string, checked bool) {
	node("input", text, A{"id": id, "type": "checkbox", "checked": checked})
}

// Select: options "a=Uno|b=Dos" o "Uno|Dos"; value = valor inicial ("" = el primero).
func Select(id, options, value string) {
	a := A{"id": id, "options": options}
	if value != "" {
		a["value"] = value
	}
	node("select", "", a)
}

func Progress(bind string, min, max float64) {
	node("progress", "", A{"bind": bind, "min": min, "max": max})
}

func Alert(text, variant string) {
	a := A{}
	if variant != "" {
		a["variant"] = variant
	}
	node("alert", text, a)
}

// Plot: gráfica de líneas; ymin == ymax → autoescala.
func Plot(id string, height int, ymin, ymax float64, points int) {
	node("plot", "", A{"id": id, "height": height, "ymin": ymin, "ymax": ymax, "points": points})
}

func Canvas(id string, width, height int) {
	node("canvas", "", A{"id": id, "width": width, "height": height})
}

// HTML: escape, HTML propio tal cual.
func HTML(code string) { node("html", "", A{"html": code}) }

// State: estado inicial que no es de ningún widget.
func State(key string, value any) { g.state[key] = clean(value) }

// --- eventos ---

// On registra fn(v) para el evento id; v es float64, string o bool (nil si el evento no trae valor).
func On(id string, fn func(v any)) {
	g.handlers[id] = func(v any, _ bool) { fn(v) }
}

// OnClick registra fn() para un botón (o cualquier evento sin valor).
func OnClick(id string, fn func()) {
	g.handlers[id] = func(any, bool) { fn() }
}

// OnReady: la ventana ya está construida.
func OnReady(fn func()) { OnClick("ui:ready", fn) }

// OnAny recibe (id, v) de los eventos sin manejador propio.
func OnAny(fn func(id string, v any)) {
	g.handlers["*"] = func(v any, _ bool) {} // marcador; se despacha aparte
	anyHandler = fn
}

var anyHandler func(id string, v any)

// Num, Str y Bool convierten el valor de un evento.
func Num(v any) float64 {
	switch x := v.(type) {
	case float64:
		return x
	case bool:
		if x {
			return 1
		}
	case string:
		var f float64
		fmt.Sscan(x, &f)
		return f
	}
	return 0
}

func Str(v any) string {
	if s, ok := v.(string); ok {
		return s
	}
	if v == nil {
		return ""
	}
	return fmt.Sprint(v)
}

func Bool(v any) bool {
	switch x := v.(type) {
	case bool:
		return x
	case float64:
		return x != 0
	case string:
		return x == "true" || x == "1"
	}
	return false
}

func safe(fn func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Fprintf(os.Stderr, "[spkui-ui] error en manejador: %v\n", r)
		}
	}()
	fn()
}

func dispatch(name, data string) {
	var m map[string]any
	if data != "" {
		_ = json.Unmarshal([]byte(data), &m)
	}
	v, hasV := m["v"]
	if strings.HasPrefix(name, "ui:") && name != "ui:ready" {
		if !hasV {
			v = data
		}
		fmt.Fprintf(os.Stderr, "[spkui-ui] %s: %v\n", name[3:], v)
		return
	}
	if f, ok := g.handlers[name]; ok && name != "*" {
		safe(func() { f(v, hasV) })
	} else if anyHandler != nil {
		safe(func() { anyHandler(name, v) })
	}
}

// --- ejecución ---

// js serializa a JSON solo-ASCII y sin <, >, & (seguro dentro de <script> y de eval).
func js(v any) string {
	var b bytes.Buffer
	enc := json.NewEncoder(&b)
	enc.SetEscapeHTML(true)
	if err := enc.Encode(v); err != nil {
		return "null"
	}
	s := strings.TrimRight(b.String(), "\n")
	var o strings.Builder
	for _, r := range s {
		switch {
		case r < 0x7f:
			o.WriteRune(r)
		case r >= 0x10000:
			r1, r2 := utf16.EncodeRune(r)
			fmt.Fprintf(&o, "\\u%04x\\u%04x", r1, r2)
		default:
			fmt.Fprintf(&o, "\\u%04x", r)
		}
	}
	return o.String()
}

// Page devuelve el HTML de la ventana (para depurar).
func Page() string {
	tree := map[string]any{"theme": g.theme, "primary": g.primary, "state": g.state, "c": g.root}
	return `<!doctype html><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1">` +
		`<link rel=stylesheet href="spork.min.css"><body><div id=app></div>` +
		`<script src="spork.min.js"></script><script src="ui.js"></script>` +
		`<script>Ui.build(` + js(tree) + `);</script>`
}

// Run arma la página y abre la ventana (goroutine principal; bloquea hasta cerrarla). Devuelve el código de salida.
func Run() (int, error) { return RunDir(".") }

// RunDir como Run, con carpeta base para los archivos propios de la página.
func RunDir(baseDir string) (int, error) {
	if err := spkui.OnMessage(dispatch); err != nil {
		return -1, err
	}
	return spkui.Run(Page(), spkui.Options{Title: g.title, Width: g.w, Height: g.h, BaseDir: baseDir, Flags: g.flags})
}

// Eval y Close actúan sobre la ventana abierta (desde un manejador o desde otra goroutine).
func Eval(code string) int { return spkui.Eval(code) }
func Close() int           { return spkui.Close() }

// Set cambia un valor (slider, texto enlazado con Bind, etc.) en la página.
func Set(key string, value any) int { return Eval("Ui.set(" + js(key) + "," + js(clean(value)) + ")") }

// Every: temporizador en la página; cada ms llega el evento name (sin datos) a OnClick/On(name).
func Every(name string, ms int) int { return Eval("Ui.every(" + js(name) + "," + fmt.Sprint(ms) + ")") }
func Cancel(name string) int        { return Eval("Ui.cancel(" + js(name) + ")") }

func floats(v []float64) []float64 {
	o := make([]float64, len(v))
	for i, x := range v {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			x = 0
		}
		o[i] = x
	}
	return o
}

// PlotData sustituye los datos de una gráfica.
func PlotData(id string, data []float64) int {
	return Eval("Ui.plot(" + js(id) + "," + js(floats(data)) + ")")
}

// Push añade valores a una gráfica (se desplaza).
func Push(id string, data ...float64) int {
	return Eval("Ui.push(" + js(id) + "," + js(floats(data)) + ")")
}
