// SSTV por micrófono con el decodificador en V: la página (sstv_v.html, de sstv.htv + dsp_v.spk) captura el audio y lo manda
// con spkui_emit; el decodificador V (módulo sstv) devuelve las filas con eval.
//
// Desde la carpeta v/:
//   v -enable-globals -path ".|@vlib|@vmodules" -prod -no-bounds-checking -o sstv_app examples/sstv_app.v
//   sstv_app            (busca sstv_v.html junto al ejecutable; o  sstv_app ruta/pagina.html)
module main

import os
import spkui
import sstv

struct App {
mut:
	lib &spkui.Lib = unsafe { nil }
	p   &sstv.Puente = unsafe { nil }
}

fn on_msg(name string, data string, user voidptr) {
	mut a := unsafe { &App(user) }
	a.p.mensaje(name, data)
}

fn main() {
	ruta := if os.args.len > 1 { os.args[1] } else { os.join_path(os.dir(os.executable()), 'sstv_v.html') }
	html := os.read_file(ruta) or {
		eprintln('no se puede leer ${ruta}: ${err}')
		exit(1)
	}
	mut lib := spkui.load('') or {
		eprintln(err)
		exit(1)
	}
	mut a := &App{
		lib: lib
		p: sstv.new_puente(48000)
	}
	a.p.eval = fn [a] (js string) {
		a.lib.eval(js)
	}
	lib.on_message(on_msg, a)
	code := lib.run(html, spkui.Options{
		title: 'SSTV (decodificador en V)'
		width: 460
		height: 900
	}) or { -1 }
	exit(code)
}
