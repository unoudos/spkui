// Prueba de ida y vuelta del decodificador SSTV (codifica una imagen sintética y la decodifica).
// Desde la carpeta v/:  v -enable-globals -path ".|@vlib|@vmodules" -prod -no-bounds-checking run examples/sstv_ida_vuelta.v
module main

import sstv
import math
import time

__global (
	rows    int
	err_sum f64
	err_n   int
	refimg  []u8
	cur_w   int
	fin_ok  bool
)

fn on_fila(y int, px []u8) {
	rows++
	for x in 0 .. cur_w {
		for c in 0 .. 3 {
			err_sum += math.abs(f64(px[x * 4 + c]) - f64(refimg[(y * cur_w + x) * 4 + c]))
			err_n++
		}
	}
}

fn main() {
	mut d := sstv.new_decoder(48000)
	d.on_fila = on_fila
	d.on_fin = fn () {
		fin_ok = true
	}
	total := time.new_stopwatch()
	for nombre in ['Robot 36', 'Martin M2', 'PD 50', 'Scottie S2'] {
		m := d.modo_por_nombre(nombre)
		refimg = sstv.imagen_sintetica(m.w, m.h)
		cur_w = m.w
		rows = 0
		err_sum = 0.0
		err_n = 0
		fin_ok = false
		t0 := time.new_stopwatch()
		sig := sstv.sstv_codifica(m, refimg, 48000)
		te := t0.elapsed().milliseconds()
		d.init(48000)
		t1 := time.new_stopwatch()
		mut i := 0
		for i < sig.len {
			d.process(sig[i..math.min(sig.len, i + 4096)])
			i += 4096
		}
		println('${nombre}: filas ${rows}/${m.h} completa=${fin_ok} error_medio=${err_sum / math.max(1.0, f64(err_n)):.3f}  (codif ${te} ms, decod ${t1.elapsed().milliseconds()} ms)')
	}
	println('total ${total.elapsed().milliseconds()} ms')
}
