// Contador con ventana spkui (mismo ejemplo que C, Go, Rust...). Ejecutar desde la carpeta v/:
//   v -path ".|@vlib|@vmodules" run examples/contador.v
import spkui

struct State {
mut:
	lib &spkui.Lib = unsafe { nil }
	n   int
}

const html = '<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="spkui_emit(\'mas\',{})">+1</button>
<button onclick="spkui_emit(\'reset\',{})">Reset</button></body>'

fn on_msg(name string, _data string, user voidptr) {
	mut s := unsafe { &State(user) }
	s.n = if name == 'mas' { s.n + 1 } else { 0 }
	s.lib.eval("document.getElementById('n').textContent = ${s.n}")
}

fn main() {
	mut lib := spkui.load('') or {
		eprintln(err)
		exit(1)
	}
	println(lib.version())
	mut s := &State{
		lib: lib
	}
	lib.on_message(on_msg, s)
	code := lib.run(html, spkui.Options{
		title:  'Contador (spkui como DLL)'
		width:  360
		height: 260
	}) or { -1 }
	println('cerrada, codigo ${code}')
	exit(code)
}
