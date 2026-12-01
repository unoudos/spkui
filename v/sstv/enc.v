// Codificador SSTV (para pruebas y para emitir por el altavoz) e imagen sintética.
module sstv

import math

struct Enc {
mut:
	out []f32
	fs  f64
	t   f64
	n   int
	ph  f64
}

fn (mut e Enc) tono(f f64, d f64) {
	e.t += d
	fin := int(math.min(f64(e.out.len), jsround(e.t * e.fs)))
	wd := dos_pi * f / e.fs
	for e.n < fin {
		e.ph += wd
		if e.ph > dos_pi {
			e.ph -= dos_pi
		}
		e.out[e.n] = f32(0.8 * math.sin(e.ph))
		e.n++
	}
}

fn (mut e Enc) barrido(vals []f32, t f64) {
	d := t / f64(vals.len)
	for v in vals {
		e.tono(1500.0 + 800.0 * math.max(0.0, math.min(255.0, f64(v))) / 255.0, d)
	}
}

fn enc_plano(img []u8, w int, y int, c int) []f32 {
	mut a := []f32{len: w}
	for x in 0 .. w {
		a[x] = f32(img[(y * w + x) * 4 + c])
	}
	return a
}

struct Ycc {
	yy []f32
	cb []f32
	cr []f32
}

fn enc_ycc_fila(img []u8, w int, y int) Ycc {
	mut yy := []f32{len: w}
	mut cb := []f32{len: w}
	mut cr := []f32{len: w}
	for x in 0 .. w {
		i := (y * w + x) * 4
		r := f64(img[i])
		g := f64(img[i + 1])
		b := f64(img[i + 2])
		yy[x] = f32(0.299 * r + 0.587 * g + 0.114 * b)
		cb[x] = f32(128.0 - 0.168736 * r - 0.331264 * g + 0.5 * b)
		cr[x] = f32(128.0 + 0.5 * r - 0.418688 * g - 0.081312 * b)
	}
	return Ycc{yy, cb, cr}
}

pub fn sstv_codifica(m &Mode, img []u8, fs int) []f32 {
	w := m.w
	h := m.h
	mut e := Enc{
		out: []f32{len: int(math.ceil((1.2 + f64(h) / f64(m.rows) * m.linea + 1.5) * f64(fs)))}
		fs: f64(fs)
	}
	e.tono(1900, 0.3)
	e.tono(1200, 0.01)
	e.tono(1900, 0.3)
	e.tono(1200, 0.03)
	mut par := 0
	for k in 0 .. 7 {
		b := (m.vis >> k) & 1
		par = par ^ b
		e.tono(if b == 1 { 1100.0 } else { 1300.0 }, 0.03)
	}
	e.tono(if par == 1 { 1100.0 } else { 1300.0 }, 0.03)
	e.tono(1200, 0.03)
	if m.tipo == 'rgb' {
		for y in 0 .. h {
			if m.scott {
				e.tono(1500, m.sep)
				e.barrido(enc_plano(img, w, y, 1), m.scan)
				e.tono(1500, m.sep)
				e.barrido(enc_plano(img, w, y, 2), m.scan)
				e.tono(1200, m.sync)
				e.tono(1500, m.pre)
				e.barrido(enc_plano(img, w, y, 0), m.scan)
			} else {
				e.tono(1200, m.sync)
				e.tono(1500, m.pre)
				for c in [1, 2, 0] {
					e.barrido(enc_plano(img, w, y, c), m.scan)
					e.tono(1500, m.sep)
				}
			}
		}
	} else if m.tipo == 'pd' {
		for y := 0; y < h; y += 2 {
			a := enc_ycc_fila(img, w, y)
			b := enc_ycc_fila(img, w, y + 1)
			mut cr := []f32{len: w}
			mut cb2 := []f32{len: w}
			for x in 0 .. w {
				cr[x] = f32((f64(a.cr[x]) + f64(b.cr[x])) / 2.0)
				cb2[x] = f32((f64(a.cb[x]) + f64(b.cb[x])) / 2.0)
			}
			e.tono(1200, m.sync)
			e.tono(1500, m.pre)
			e.barrido(a.yy, m.scan)
			e.barrido(cr, m.scan)
			e.barrido(cb2, m.scan)
			e.barrido(b.yy, m.scan)
		}
	} else {
		for y in 0 .. h {
			y0 := y - (y & 1)
			a := enc_ycc_fila(img, w, y0)
			b := enc_ycc_fila(img, w, y0 + 1)
			c := enc_ycc_fila(img, w, y)
			mut ch := []f32{len: 160}
			for i in 0 .. 160 {
				x0 := 2 * i
				x1 := x0 + 1
				ch[i] = if (y & 1) == 0 {
					f32((f64(a.cr[x0]) + f64(a.cr[x1]) + f64(b.cr[x0]) + f64(b.cr[x1])) / 4.0)
				} else {
					f32((f64(a.cb[x0]) + f64(a.cb[x1]) + f64(b.cb[x0]) + f64(b.cb[x1])) / 4.0)
				}
			}
			e.tono(1200, 0.009)
			e.tono(1500, 0.003)
			e.barrido(c.yy, 0.088)
			e.tono(if (y & 1) == 0 { 1500.0 } else { 2300.0 }, 0.0045)
			e.tono(1900, 0.0015)
			e.barrido(ch, 0.044)
		}
	}
	return e.out
}

// imagen sintética (barras de color, degradado, círculo) para las pruebas
pub fn imagen_sintetica(w int, h int) []u8 {
	mut px := []u8{len: w * h * 4}
	barras := [[255.0, 255.0, 255.0], [255.0, 255.0, 0.0], [0.0, 255.0, 255.0], [0.0, 255.0, 0.0],
		[255.0, 0.0, 255.0], [255.0, 0.0, 0.0], [0.0, 0.0, 255.0], [0.0, 0.0, 0.0]]
	hf := f64(h)
	wf := f64(w)
	for y in 0 .. h {
		for x in 0 .. w {
			mut c := [30.0, 58.0, 138.0]
			if f64(y) < hf * 0.25 {
				c = barras[int(math.floor(f64(x) * 8.0 / wf))].clone()
			} else if f64(y) < hf * 0.37 {
				v := 255.0 * f64(x) / (wf - 1.0)
				c = [v, v, v]
			} else {
				dx := f64(x) - wf * 0.78
				dy := f64(y) - hf * 0.68
				if dx * dx + dy * dy < (hf * 0.17) * (hf * 0.17) {
					c = [245.0, 158.0, 11.0]
				}
			}
			i := (y * w + x) * 4
			px[i] = clamp_u8(c[0])
			px[i + 1] = clamp_u8(c[1])
			px[i + 2] = clamp_u8(c[2])
			px[i + 3] = 255
		}
	}
	return px
}
