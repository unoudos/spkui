// Puente entre la página (sstv.htv) y el decodificador: recibe los spkui_emit y devuelve las filas con eval.
module sstv

import encoding.base64
import math

pub struct Puente {
pub mut:
	dec  &Decoder
	eval fn (string) = fn (js string) {}
}

pub fn new_puente(fs int) &Puente {
	mut p := &Puente{
		dec: new_decoder(fs)
	}
	p.dec.on_log = fn [mut p] (t string) {
		p.eval('__sstv.log(${js_str(t)})')
	}
	p.dec.on_modo = fn [mut p] (m &Mode) {
		p.eval('__sstv.modo(${m.vis})')
	}
	p.dec.on_fila = fn [mut p] (y int, px []u8) {
		p.eval('__sstv.fila(${y},"${base64.encode(px)}")')
	}
	p.dec.on_fin = fn [mut p] () {
		p.eval('__sstv.fin()')
	}
	p.dec.on_aborta = fn [mut p] () {
		p.eval('__sstv.aborta()')
	}
	return p
}

fn js_str(s string) string {
	return '"' + s.replace('\\', '\\\\').replace('"', '\\"').replace('\n', ' ') + '"'
}

// valor entero de "clave":N en un JSON sencillo
fn json_int(data string, clave string) int {
	i := data.index('"${clave}":') or { return 0 }
	mut j := i + clave.len + 3
	mut fin := j
	for fin < data.len && (data[fin] == `-` || (data[fin] >= `0` && data[fin] <= `9`)) {
		fin++
	}
	return data[j..fin].int()
}

// valor texto de "clave":"..." (sin comillas escapadas: base64)
fn json_txt(data string, clave string) string {
	i := data.index('"${clave}":"') or { return '' }
	j := i + clave.len + 4
	k := data.index_after('"', j) or { return '' }
	return data[j..k]
}

pub fn f32_a_bytes(x []f32) []u8 {
	mut b := []u8{len: x.len * 4}
	for i, v in x {
		u := math.f32_bits(v)
		b[i * 4] = u8(u)
		b[i * 4 + 1] = u8(u >> 8)
		b[i * 4 + 2] = u8(u >> 16)
		b[i * 4 + 3] = u8(u >> 24)
	}
	return b
}

fn bytes_a_f32(b []u8) []f32 {
	mut x := []f32{len: b.len / 4}
	for i in 0 .. x.len {
		u := u32(b[i * 4]) | (u32(b[i * 4 + 1]) << 8) | (u32(b[i * 4 + 2]) << 16) | (u32(b[i * 4 + 3]) << 24)
		x[i] = math.f32_from_bits(u)
	}
	return x
}

// manejador de los spkui_emit(nombre, datos) de la página
pub fn (mut p Puente) mensaje(name string, data string) {
	match name {
		'init' {
			p.dec.init(json_int(data, 'fs'))
		}
		'forzar' {
			vis := json_int(data, 'vis')
			p.dec.forzar(if vis < 0 { unsafe { nil } } else { p.dec.modo_por_vis(vis) })
		}
		'audio' {
			p.dec.process(bytes_a_f32(base64.decode(json_txt(data, 'b'))))
			d := p.dec
			f := if math.is_nan(d.st_f) { 'null' } else { '${d.st_f:.2f}' }
			p.eval('__sstv.estado(${d.st_level:.6f},${f},${js_str(d.st_diag)},${d.st_fila},${js_str(d.st_estado)})')
		}
		else {}
	}
}
