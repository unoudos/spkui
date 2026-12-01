// Contador con la capa de widgets (sin HTML). Ejecutar desde la carpeta v/:
//   v -path ".|@vlib|@vmodules" run examples/ui_contador.v
import spkui

struct App {
mut:
	u &spkui.Ui = unsafe { nil }
	n int
}

fn on_event(id string, _data string, user voidptr) {
	mut a := unsafe { &App(user) }
	match id {
		'mas' {
			a.n++
			a.u.set_num('n', f64(a.n))
		}
		'reset' {
			a.n = 0
			a.u.set_num('n', 0)
		}
		else {}
	}
}

fn main() {
	lib := spkui.load('') or {
		eprintln(err)
		exit(1)
	}
	mut u := spkui.new_ui(lib, 'Contador', 360, 260)
	mut app := &App{
		u: u
	}
	u.h1('Contador')
	u.bind('n', 'Valor: {}', -1)
	u.row()
	u.button('mas', '+1')
	u.button_v('reset', 'Reset', 'outlined')
	u.end()
	u.state_num('n', 0)
	u.on(on_event, app)
	code := u.run() or { -1 }
	exit(code)
}
