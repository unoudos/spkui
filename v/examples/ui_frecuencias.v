// Receptor de frecuencias (equivalente a demo_ui.c, ui_frecuencias.py/.ts/.php). Ejecutar desde la carpeta v/:
//   v -path ".|@vlib|@vmodules" run examples/ui_frecuencias.v
import spkui
import math
import rand

const n_pts = 256

struct App {
mut:
	u         &spkui.Ui = unsafe { nil }
	freq      f64      = 433.9
	gain      f64      = 40.0
	barriendo bool
	promediar bool // con «Promediar» el ruido baja y el pico se estabiliza
	prom      []f64 // media móvil exponencial de las últimas pasadas
	paso      int // el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva de flotantes
}

// Un pico en la frecuencia elegida (su altura depende de la ganancia) más ruido; ventana 430–440 MHz.
fn espectro(a &App) {
	mut b := unsafe { &App(a) }
	mut d := []f64{len: n_pts}
	for i in 0 .. n_pts {
		f := 430.0 + 10.0 * f64(i) / f64(n_pts - 1)
		pico := math.exp(-math.pow((f - a.freq) / 0.15, 2.0))
		d[i] = -90.0 + a.gain * 0.5 * pico + rand.f64() * 4.0
	}
	if b.promediar {
		if b.prom.len == 0 {
			b.prom = d.clone()
		} else {
			for i in 0 .. n_pts {
				b.prom[i] = 0.8 * b.prom[i] + 0.2 * d[i]
			}
		}
		a.u.plot_data('espectro', b.prom)
	} else {
		b.prom = []f64{}
		a.u.plot_data('espectro', d)
	}
}

fn on_event(id string, data string, user voidptr) {
	mut a := unsafe { &App(user) }
	match id {
		'ui:ready' {
			espectro(a)
		}
		'freq' {
			a.freq = spkui.ui_num(data)
			espectro(a)
		}
		'gain' {
			a.gain = spkui.ui_num(data)
			espectro(a)
		}
		'barrido' { // pulsa: empieza a barrer 430→440; otra vez: para
			a.barriendo = !a.barriendo
			if a.barriendo {
				a.paso = 0
				a.freq = 430.0
				a.u.every('tick', 40) // temporizador en la página: llega "tick" cada 40 ms
			} else {
				a.u.cancel('tick')
			}
			a.u.set_str('estado', if a.barriendo { 'barriendo…' } else { 'barrido parado' })
		}
		'tick' {
			a.paso++
			a.freq = math.round((430.0 + f64(a.paso) * 0.1) * 10.0) / 10.0
			if a.paso >= 100 {
				a.freq = 440.0
				a.barriendo = false
				a.u.cancel('tick')
				a.u.set_str('estado', 'barrido terminado')
			}
			a.u.set_num('freq', a.freq)
			espectro(a)
		}
		'reset' {
			a.barriendo = false
			a.prom = []f64{}
			a.u.cancel('tick')
			a.freq = 433.9
			a.u.set_num('freq', a.freq)
			espectro(a)
		}
		'modo' {
			a.u.set_str('estado', 'modo ${spkui.ui_str(data)}')
		}
		'avg' {
			a.promediar = spkui.ui_bool(data)
			a.prom = []f64{}
			a.u.set_str('estado', if spkui.ui_bool(data) { 'promediado ON' } else { 'promediado OFF' })
		}
		else {}
	}
}

fn main() {
	lib := spkui.load('') or {
		eprintln(err)
		exit(1)
	}
	mut u := spkui.new_ui(lib, 'Receptor', 520, 680)
	mut app := &App{
		u: u
	}

	u.card()
	u.h3('Sintonía')
	u.bind('freq', 'Frecuencia: {} MHz', 1)
	u.slider_ex('freq', 430, 440, 0.1, 433.9, true)
	u.bind('gain', 'Ganancia: {} dB', 0)
	u.slider_ex('gain', 0, 100, 1, 40, true)
	u.progress('gain', 0, 100)
	u.end()

	u.row()
	u.select_('modo', 'fm=FM|am=AM|usb=USB', 'fm')
	u.tag('input', 'id=avg type=checkbox', 'Promediar') // forma genérica con nombres HTML
	u.end()
	u.row()
	u.bind('estado', 'Estado: {}', -1)
	u.end()
	u.plot('espectro', 200, -100, -30, n_pts)
	u.row()
	u.button('barrido', 'Barrido')
	u.button_v('reset', 'Reset', 'outlined')
	u.end()

	u.state_str('estado', 'listo')
	u.on(on_event, app)
	code := u.run() or { -1 }
	exit(code)
}
