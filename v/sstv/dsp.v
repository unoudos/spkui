// DSP de SSTV en V: port de dsp.spk (demodulador FM, decodificador en flujo y codificador de pruebas).
module sstv

import math

#include <math.h>

fn C.sin(x f64) f64
fn C.cos(x f64) f64
fn C.floor(x f64) f64

@[inline]
fn csincos(x f64) (f64, f64) {
	return C.sin(x), C.cos(x)
}

const dos_pi = 2.0 * math.pi
const wp = 0.004
const tolp = 0.005

pub struct Mode {
pub:
	nombre string
	vis    int
	w      int
	h      int
	tipo   string // rgb | pd | r36
	sync   f64
	scan   f64
	linea  f64
	rows   int
	off    []f64
	first  f64
	fin    f64
	ini    f64
	pre    f64
	sep    f64
	scott  bool
}

fn jsround(x f64) f64 {
	return C.floor(x + 0.5)
}

// Uint8ClampedArray: redondeo half-even y saturación
fn clamp_u8(v f64) u8 {
	if math.is_nan(v) || v <= 0.0 {
		return 0
	}
	if v >= 255.0 {
		return 255
	}
	f := math.floor(v)
	d := v - f
	if d < 0.5 {
		return u8(f)
	}
	if d > 0.5 {
		return u8(f + 1.0)
	}
	return if int(f) % 2 == 0 { u8(f) } else { u8(f + 1.0) }
}

fn modo_rgb(nombre string, vis int, t f64, scott bool) Mode {
	sync := if scott { 0.009 } else { 0.004862 }
	pre := if scott { 0.0015 } else { 0.000572 }
	sep := pre
	g := sync + pre
	b := g + t + sep
	r := b + t + sep
	off := if scott { [sync + pre, -(2 * t + sep), -t] } else { [r, g, b] }
	linea := if scott { sync + pre + 3 * t + 2 * sep } else { sync + pre + 3 * t + 3 * sep }
	return Mode{
		nombre: nombre
		vis: vis
		w: 320
		h: 256
		tipo: 'rgb'
		sync: sync
		scan: t
		linea: linea
		rows: 1
		off: off
		first: if scott { 2 * t + 2 * sep } else { 0.0 }
		fin: math.max(math.max(off[0], off[1]), off[2]) + t
		ini: math.min(math.min(0.0, off[0]), math.min(off[1], off[2]))
		pre: pre
		sep: sep
		scott: scott
	}
}

fn modo_pd(nombre string, vis int, w int, h int, t f64) Mode {
	sync := 0.02
	pre := 0.00208
	off := [sync + pre, sync + pre + t, sync + pre + 2 * t, sync + pre + 3 * t]
	return Mode{
		nombre: nombre
		vis: vis
		w: w
		h: h
		tipo: 'pd'
		sync: sync
		scan: t
		linea: sync + pre + 4 * t
		rows: 2
		off: off
		first: 0
		fin: off[3] + t
		ini: 0
		pre: pre
	}
}

pub fn all_modes() []&Mode {
	mut ms := []Mode{}
	ms << modo_rgb('Martin M1', 44, 0.146432, false)
	ms << modo_rgb('Martin M2', 40, 0.073216, false)
	ms << modo_rgb('Scottie S1', 60, 0.13824, true)
	ms << modo_rgb('Scottie S2', 56, 0.088064, true)
	ms << modo_rgb('Scottie DX', 76, 0.3456, true)
	ms << Mode{
		nombre: 'Robot 36'
		vis: 8
		w: 320
		h: 240
		tipo: 'r36'
		sync: 0.009
		scan: 0.088
		linea: 0.15
		rows: 1
		off: [0.012]
		first: 0
		fin: 0.15
		ini: 0
		pre: 0.003
	}
	ms << modo_pd('PD 50', 93, 320, 256, 0.09152)
	ms << modo_pd('PD 90', 99, 320, 256, 0.17024)
	ms << modo_pd('PD 120', 95, 640, 496, 0.1216)
	ms << modo_pd('PD 160', 98, 512, 400, 0.195584)
	ms << modo_pd('PD 180', 96, 640, 496, 0.18304)
	ms << modo_pd('PD 240', 97, 640, 496, 0.24448)
	ms << modo_pd('PD 290', 94, 800, 616, 0.2288)
	mut out := []&Mode{}
	for m in ms {
		out << &Mode{
			...m
		}
	}
	return out
}

enum Estado {
	buscar
	bloqueo
	imagen
}

pub fn (e Estado) str() string {
	return match e {
		.buscar { 'buscar' }
		.bloqueo { 'bloqueo' }
		.imagen { 'imagen' }
	}
}

pub struct Decoder {
pub mut:
	modos      []&Mode
	ordenados  []&Mode
	// callbacks hacia la aplicación
	on_log     fn (string)         = fn (s string) {}
	on_modo    fn (&Mode)          = fn (m &Mode) {}
	on_fila    fn (int, []u8)      = fn (y int, px []u8) {}
	on_fin     fn ()               = fn () {}
	on_aborta  fn ()               = fn () {}
	// demodulador FM
	fm_fs      f64
	fm_d       int
	fm_fsd     f64
	fm_l       int
	fm_cr      f64
	fm_ci      f64
	fm_pr      f64
	fm_pi      f64
	fm_b1r     []f64
	fm_b1i     []f64
	fm_b2r     []f64
	fm_b2i     []f64
	fm_k       int
	fm_s1r     f64
	fm_s1i     f64
	fm_s2r     f64
	fm_s2i     f64
	fm_zr0     f64
	fm_zi0     f64
	fm_ar      f64
	fm_ai      f64
	fm_ac      int
	fm_cap     int
	fm_len     int
	fm_base    int
	fm_re      []f32
	fm_im      []f32
	fm_zr      []f32
	fm_zi      []f32
	// decodificador
	estado     Estado = .buscar
	forzado    &Mode  = unsafe { nil }
	scan_t     f64
	modo       &Mode = unsafe { nil }
	esperado   f64
	fila       int
	fallos     int
	tol        f64
	r36y       []f32
	r36cr      []f32
	pulsos     [][2]f64
	r_ini      f64
	r_fin      f64
	pulso_t    f64
	ult_diag   f64
	ult_texto  string
	ult_aviso  f64
	// lo que lee la página
	st_level   f64
	st_f       f64
	st_diag    string
	st_fila    int
	st_estado  string
}

pub fn new_decoder(fs int) &Decoder {
	mut d := &Decoder{}
	d.modos = all_modes()
	d.ordenados = d.modos.clone()
	d.ordenados.sort_with_compare(fn (a &&Mode, b &&Mode) int {
		x := (*a).linea - (*b).linea
		return if x < 0 { -1 } else if x > 0 { 1 } else { 0 }
	})
	d.init(fs)
	return d
}

pub fn (mut d Decoder) init(fs int) {
	d.fm_init(fs)
	d.estado = .buscar
	d.forzado = unsafe { nil }
	d.scan_t = 0.0
	d.modo = unsafe { nil }
	d.esperado = 0.0
	d.fila = 0
	d.fallos = 0
	d.tol = 0.02
	d.r36y = []f32{}
	d.r36cr = []f32{}
	d.pulsos = [][2]f64{}
	d.r_ini = -1.0
	d.r_fin = -1.0
	d.pulso_t = 0.0
	d.ult_diag = 0.0
	d.ult_texto = ''
	d.ult_aviso = -10.0
	d.st_level = 0.0
	d.st_f = math.nan()
	d.st_diag = ''
	d.st_fila = 0
	d.st_estado = 'buscar'
}

fn (mut d Decoder) fm_init(fs int) {
	f := f64(fs)
	d.fm_fs = f
	d.fm_d = int(math.max(1.0, jsround(f / 24000.0)))
	d.fm_fsd = f / f64(d.fm_d)
	d.fm_l = int(math.max(3.0, jsround(f / 3200.0)))
	w0 := 2.0 * math.pi * 1900.0 / f
	d.fm_cr = math.cos(w0)
	d.fm_ci = -math.sin(w0)
	d.fm_pr = 1.0
	d.fm_pi = 0.0
	d.fm_b1r = []f64{len: d.fm_l}
	d.fm_b1i = []f64{len: d.fm_l}
	d.fm_b2r = []f64{len: d.fm_l}
	d.fm_b2i = []f64{len: d.fm_l}
	d.fm_k = 0
	d.fm_s1r = 0.0
	d.fm_s1i = 0.0
	d.fm_s2r = 0.0
	d.fm_s2i = 0.0
	d.fm_zr0 = 0.0
	d.fm_zi0 = 0.0
	d.fm_ar = 0.0
	d.fm_ai = 0.0
	d.fm_ac = 0
	d.fm_cap = 262144
	d.fm_len = 0
	d.fm_base = 0
	d.fm_re = []f32{len: d.fm_cap}
	d.fm_im = []f32{len: d.fm_cap}
	d.fm_zr = []f32{len: d.fm_cap}
	d.fm_zi = []f32{len: d.fm_cap}
}

fn (mut d Decoder) fm_crece() {
	nc := d.fm_cap * 2
	mut r2 := []f32{len: nc}
	mut i2 := []f32{len: nc}
	mut r3 := []f32{len: nc}
	mut i3 := []f32{len: nc}
	for i in 0 .. d.fm_len {
		r2[i] = d.fm_re[i]
		i2[i] = d.fm_im[i]
		r3[i] = d.fm_zr[i]
		i3[i] = d.fm_zi[i]
	}
	d.fm_re = r2
	d.fm_im = i2
	d.fm_zr = r3
	d.fm_zi = i3
	d.fm_cap = nc
}

fn (mut d Decoder) fm_push(x []f32) {
	mut pr := d.fm_pr
	mut pi := d.fm_pi
	cr := d.fm_cr
	ci := d.fm_ci
	mut s1r := d.fm_s1r
	mut s1i := d.fm_s1i
	mut s2r := d.fm_s2r
	mut s2i := d.fm_s2i
	mut zr0 := d.fm_zr0
	mut zi0 := d.fm_zi0
	mut ar := d.fm_ar
	mut ai := d.fm_ai
	mut ac := d.fm_ac
	mut k := d.fm_k
	l := d.fm_l
	dd := d.fm_d
	unsafe {
		mut b1r := &f64(d.fm_b1r.data)
		mut b1i := &f64(d.fm_b1i.data)
		mut b2r := &f64(d.fm_b2r.data)
		mut b2i := &f64(d.fm_b2i.data)
		for idx in 0 .. x.len {
			v := f64(x[idx])
			mr := v * pr
			mi := v * pi
			nr := pr * cr - pi * ci
			pi = pr * ci + pi * cr
			pr = nr
			s1r += mr - b1r[k]
			b1r[k] = mr
			s1i += mi - b1i[k]
			b1i[k] = mi
			s2r += s1r - b2r[k]
			b2r[k] = s1r
			s2i += s1i - b2i[k]
			b2i[k] = s1i
			k = if k + 1 == l { 0 } else { k + 1 }
			ar += s2r * zr0 + s2i * zi0
			ai += s2i * zr0 - s2r * zi0
			zr0 = s2r
			zi0 = s2i
			ac++
			if ac == dd {
				if d.fm_len == d.fm_cap {
					d.fm_crece()
				}
				n := d.fm_len
				d.fm_re[n] = f32(ar)
				d.fm_im[n] = f32(ai)
				d.fm_zr[n] = f32(s2r)
				d.fm_zi[n] = f32(s2i)
				d.fm_len++
				ar = 0.0
				ai = 0.0
				ac = 0
			}
		}
	}
	m := math.sqrt(pr * pr + pi * pi)
	d.fm_pr = pr / m
	d.fm_pi = pi / m
	d.fm_s1r = s1r
	d.fm_s1i = s1i
	d.fm_s2r = s2r
	d.fm_s2i = s2i
	d.fm_zr0 = zr0
	d.fm_zi0 = zi0
	d.fm_ar = ar
	d.fm_ai = ai
	d.fm_ac = ac
	d.fm_k = k
}

fn (mut d Decoder) fm_drop_before(idx f64) {
	mut n := int(math.floor(idx)) - d.fm_base
	if n < 60000 {
		return
	}
	if n > d.fm_len {
		n = d.fm_len
	}
	rest := d.fm_len - n
	for i in 0 .. rest {
		d.fm_re[i] = d.fm_re[n + i]
		d.fm_im[i] = d.fm_im[n + i]
		d.fm_zr[i] = d.fm_zr[n + i]
		d.fm_zi[i] = d.fm_zi[n + i]
	}
	d.fm_len -= n
	d.fm_base += n
}

fn (d &Decoder) fm_now() f64 {
	return f64(d.fm_base + d.fm_len) / d.fm_fsd
}

// frecuencia media entre dos índices absolutos (a la tasa fsd); NaN si faltan datos
fn (d &Decoder) fm_freq(i0 f64, i1 f64) f64 {
	a := int(jsround(i0)) - d.fm_base
	mut b := int(jsround(i1)) - d.fm_base
	if b <= a {
		b = a + 1
	}
	if a < 0 || b > d.fm_len {
		return math.nan()
	}
	mut sr := 0.0
	mut si := 0.0
	unsafe {
		re := &f32(d.fm_re.data)
		im := &f32(d.fm_im.data)
		for i in a .. b {
			sr += f64(re[i])
			si += f64(im[i])
		}
	}
	if sr == 0.0 && si == 0.0 {
		return math.nan()
	}
	return 1900.0 + math.atan2(si, sr) * d.fm_fs / dos_pi
}

// fracción de la energía de la ventana que es un tono de 1200 Hz (0 a 1)
fn (d &Decoder) fm_rho(i0 f64, i1 f64) f64 {
	a := int(jsround(i0)) - d.fm_base
	mut b := int(jsround(i1)) - d.fm_base
	if b <= a {
		b = a + 1
	}
	if a < 0 || b > d.fm_len {
		return math.nan()
	}
	kk := 2.0 * math.pi * 700.0 / d.fm_fsd
	mut sr := 0.0
	mut si := 0.0
	mut pw := 0.0
	base := f64(d.fm_base)
	// oscilador por rotación: seno y coseno exactos solo al inicio de la ventana
	mut sn, mut c := csincos(kk * (base + f64(a)))
	dsn, dc := csincos(kk)
	unsafe {
		zr := &f32(d.fm_zr.data)
		zi := &f32(d.fm_zi.data)
		for i in a .. b {
			xr := f64(zr[i])
			xi := f64(zi[i])
			sr += xr * c - xi * sn
			si += xr * sn + xi * c
			pw += xr * xr + xi * xi
			nc := c * dc - sn * dsn
			sn = sn * dc + c * dsn
			c = nc
		}
	}
	if pw == 0.0 {
		return math.nan()
	}
	return (sr * sr + si * si) / (f64(b - a) * pw)
}

fn (d &Decoder) ff(t0 f64, t1 f64) f64 {
	return d.fm_freq(t0 * d.fm_fsd, t1 * d.fm_fsd)
}

fn (d &Decoder) rr(t0 f64, t1 f64) f64 {
	return d.fm_rho(t0 * d.fm_fsd, t1 * d.fm_fsd)
}

fn val(f f64) f64 {
	if math.is_nan(f) {
		return 0.0
	}
	return math.max(0.0, math.min(255.0, (f - 1500.0) / 800.0 * 255.0))
}

fn ventana_sync(sync_t f64) f64 {
	return math.max(0.0024, math.min(0.008, 0.5 * sync_t))
}

fn (d &Decoder) canal(t0 f64, t f64, w int) []f32 {
	mut out := []f32{len: w}
	wf := f64(w)
	for j in 0 .. w {
		jf := f64(j)
		out[j] = f32(val(d.ff(t0 + jf * t / wf, t0 + (jf + 1.0) * t / wf)))
	}
	return out
}

fn ycc(y []f32, cr []f32, cb2 []f32, w int) []u8 {
	mut px := []u8{len: w * 4}
	for x in 0 .. w {
		c1 := if cr.len > 0 { f64(cr[int(math.min(f64(cr.len - 1), math.floor(f64(x) * f64(cr.len) / f64(w))))]) - 128.0 } else { 0.0 }
		c2 := if cb2.len > 0 { f64(cb2[int(math.min(f64(cb2.len - 1), math.floor(f64(x) * f64(cb2.len) / f64(w))))]) - 128.0 } else { 0.0 }
		yy := f64(y[x])
		px[x * 4] = clamp_u8(yy + 1.402 * c1)
		px[x * 4 + 1] = clamp_u8(yy - 0.344136 * c2 - 0.714136 * c1)
		px[x * 4 + 2] = clamp_u8(yy + 1.772 * c2)
		px[x * 4 + 3] = 255
	}
	return px
}

fn (d &Decoder) emite(y int, px []u8) {
	if y >= 0 && y < d.modo.h {
		d.on_fila(y, px)
	}
}

// inicio (s) del pulso de sync más largo cerca de esp; NaN si no hay
fn (d &Decoder) busca_sync(esp f64, tol f64, sync_t f64, estricto bool) f64 {
	ws := ventana_sync(sync_t)
	mut ini := -1.0
	mut fin := -1.0
	mut m_ini := -1.0
	mut m_fin := -1.0
	mut m_len := -1.0
	mut a := esp - tol - 0.3 * ws
	a1 := esp + tol + sync_t - 0.7 * ws
	for a <= a1 {
		if d.rr(a, a + ws) > 0.25 {
			if ini < 0 {
				ini = a
			}
			fin = a
		} else {
			if ini >= 0 && fin - ini > m_len {
				m_len = fin - ini
				m_ini = ini
				m_fin = fin
			}
			ini = -1.0
		}
		a += 0.0002
	}
	if ini >= 0 && fin - ini > m_len {
		m_len = fin - ini
		m_ini = ini
		m_fin = fin
	}
	if m_ini < 0 || m_len < 0.55 * sync_t {
		return math.nan()
	}
	if estricto && math.abs(m_len - sync_t) > 0.3 * sync_t {
		return math.nan()
	}
	return m_fin + 0.5 * ws - sync_t
}

fn (mut d Decoder) empieza(m &Mode, t0 f64, tol f64) {
	d.modo = unsafe { m }
	d.esperado = t0
	d.fila = 0
	d.fallos = 0
	d.tol = tol
	d.r36y = []f32{}
	d.r36cr = []f32{}
	d.pulsos = [][2]f64{}
	d.r_ini = -1.0
	d.estado = .imagen
	d.on_modo(m)
}

// sin VIS: se rastrean los pulsos de 1200 Hz (sync)
fn (mut d Decoder) rastrea_pulsos() {
	now := d.fm_now()
	if d.pulso_t < now - 6 {
		d.pulso_t = now - 6
	}
	mut a := d.pulso_t
	for a + wp <= now - 0.03 {
		if d.rr(a, a + wp) > 0.25 {
			if d.r_ini < 0 {
				d.r_ini = a
			}
			d.r_fin = a
		} else if d.r_ini >= 0 {
			ancho := d.r_fin - d.r_ini
			if ancho >= 0.0035 && ancho <= 0.03 {
				d.pulsos << [d.r_fin + 0.5 * wp, ancho]!
			}
			d.r_ini = -1.0
		}
		a += 0.0005
	}
	d.pulso_t = a
	for d.pulsos.len > 80 {
		d.pulsos.delete(0)
	}
}

fn (d &Decoder) busca_pulso(t f64, s_t f64) ?[2]f64 {
	mut i := d.pulsos.len - 1
	for i >= 0 {
		p := d.pulsos[i]
		if p[0] < t - tolp {
			break
		}
		if math.abs(p[0] - t) <= tolp && math.abs(p[1] - s_t) <= 0.35 * s_t + 0.0006 {
			return p
		}
		i--
	}
	return none
}

fn (mut d Decoder) cadencia_pulsos() bool {
	n := d.pulsos.len
	mut i := n - 1
	for i >= 3 && i >= n - 12 {
		p3 := d.pulsos[i]
		for m in d.ordenados {
			if math.abs(p3[1] - m.sync) > 0.35 * m.sync + 0.0006 {
				continue
			}
			p2 := d.busca_pulso(p3[0] - m.linea, m.sync) or { continue }
			p1 := d.busca_pulso(p2[0] - m.linea, m.sync) or { continue }
			p0 := d.busca_pulso(p1[0] - m.linea, m.sync) or { continue }
			d.on_log('modo ' + m.nombre + ' reconocido por la cadencia de sync (sin VIS)')
			d.scan_t = p0[0] - m.sync + 0.01
			d.empieza(m, p0[0] - m.sync, 0.004)
			return true
		}
		i--
	}
	return false
}

fn mediana(v []f64) f64 {
	mut b := v.clone()
	b.sort()
	return b[b.len / 2]
}

fn (mut d Decoder) diagnostico() {
	now := d.fm_now()
	if now - d.ult_diag < 3 {
		return
	}
	d.ult_diag = now
	mut rec := [][2]f64{}
	for p in d.pulsos {
		if p[0] > now - 8 {
			rec << p
		}
	}
	mut txt := '${rec.len} pulsos de 1200 Hz en 8 s'
	if rec.len >= 2 {
		mut iv := []f64{}
		mut an := []f64{}
		for p in rec {
			an << p[1]
		}
		for i in 1 .. rec.len {
			iv << rec[i][0] - rec[i - 1][0]
		}
		mi := mediana(iv)
		mut cerca := ''
		for m in d.ordenados {
			if math.abs(m.linea - mi) / m.linea < 0.05 {
				cerca = m.nombre
			}
		}
		txt = '${rec.len} pulsos de sync · cada ${int(jsround(mi * 1000))} ms · ancho ${mediana(an) * 1000:.1f} ms' +
			(if cerca != '' { ' → parece ' + cerca } else { '' })
	}
	d.st_diag = txt
	if txt != d.ult_texto {
		d.ult_texto = txt
		d.on_log('sync: ' + txt)
	}
}

pub fn (d &Decoder) modo_por_vis(v int) &Mode {
	for m in d.modos {
		if m.vis == v {
			return m
		}
	}
	return unsafe { nil }
}

fn (mut d Decoder) paso_buscar() bool {
	d.rastrea_pulsos()
	for d.scan_t + 0.32 <= d.fm_now() {
		p := d.scan_t
		d.scan_t += 0.004
		if !(d.rr(p + 0.010, p + 0.020) > 0.35) {
			continue
		}
		fl := d.ff(p - 0.15, p - 0.012)
		if !(fl > 1830 && fl < 1970) {
			continue
		}
		mut s := p
		mut a := p - 0.02
		for a <= p + 0.03 {
			if d.rr(a, a + 0.004) > 0.25 {
				s = a + 0.002
				break
			}
			a += 0.0005
		}
		mut bits := 0
		mut unos := 0
		mut ok := true
		for k in 0 .. 8 {
			kf := f64(k)
			fb := d.ff(s + 0.03 * (kf + 1) + 0.006, s + 0.03 * (kf + 2) - 0.006)
			if math.is_nan(fb) || fb < 1020 || fb > 1380 {
				ok = false
				break
			}
			bit := if fb < 1200 { 1 } else { 0 }
			if k < 7 {
				bits = bits | (bit << k)
			}
			unos += bit
		}
		if !ok || (unos & 1) != 0 {
			if s - d.ult_aviso > 1 {
				d.ult_aviso = s
				d.on_log('posible VIS descartado (bits o paridad no válidos): señal con ruido o distorsionada')
			}
			continue
		}
		if !(d.rr(s + 0.276, s + 0.294) > 0.35) {
			continue
		}
		m := d.modo_por_vis(bits)
		if isnil(m) {
			d.on_log('VIS ${bits}: modo no soportado')
			d.scan_t = s + 0.3
			continue
		}
		d.on_log('VIS ${bits} → ${m.nombre}')
		d.scan_t = s + 0.3
		d.empieza(m, s + 0.3 + m.first, 0.03)
		return true
	}
	if d.cadencia_pulsos() {
		return true
	}
	d.diagnostico()
	d.fm_drop_before((math.min(d.scan_t, d.fm_now()) - 4.0) * d.fm_fsd)
	return false
}

// con el modo elegido a mano, se busca una cadena de pulsos de sync a distancia de una línea
fn (mut d Decoder) paso_bloqueo() bool {
	m := d.forzado
	for d.scan_t + 2 * m.linea + 0.03 <= d.fm_now() {
		p := d.scan_t
		d.scan_t += 0.003
		t0 := d.busca_sync(p, 0.0015, m.sync, true)
		if math.is_nan(t0) {
			continue
		}
		t1 := d.busca_sync(t0 + m.linea, 0.004, m.sync, true)
		if math.is_nan(t1) {
			continue
		}
		t2 := d.busca_sync(t1 + m.linea, 0.004, m.sync, true)
		if math.is_nan(t2) {
			continue
		}
		d.scan_t = t0 + 0.01
		d.on_log('sync encontrado sin VIS')
		d.empieza(m, t0, 0.004)
		return true
	}
	d.fm_drop_before((d.scan_t - 1.0) * d.fm_fsd)
	return false
}

fn (mut d Decoder) termina_imagen(fin bool) {
	d.estado = if !isnil(d.forzado) { Estado.bloqueo } else { Estado.buscar }
	d.scan_t = math.max(d.scan_t, d.esperado)
	d.pulso_t = math.max(d.pulso_t, d.esperado)
	d.r_ini = -1.0
	if fin {
		d.on_fin()
	} else {
		d.on_aborta()
	}
}

fn (mut d Decoder) decodifica(t_s f64) {
	m := d.modo
	w := m.w
	if m.tipo == 'rgb' {
		r := d.canal(t_s + m.off[0], m.scan, w)
		g := d.canal(t_s + m.off[1], m.scan, w)
		b := d.canal(t_s + m.off[2], m.scan, w)
		mut px := []u8{len: w * 4}
		for x in 0 .. w {
			px[x * 4] = clamp_u8(f64(r[x]))
			px[x * 4 + 1] = clamp_u8(f64(g[x]))
			px[x * 4 + 2] = clamp_u8(f64(b[x]))
			px[x * 4 + 3] = 255
		}
		d.emite(d.fila, px)
		d.fila++
	} else if m.tipo == 'pd' {
		ye := d.canal(t_s + m.off[0], m.scan, w)
		ry := d.canal(t_s + m.off[1], m.scan, w)
		by := d.canal(t_s + m.off[2], m.scan, w)
		yo := d.canal(t_s + m.off[3], m.scan, w)
		d.emite(d.fila, ycc(ye, ry, by, w))
		d.emite(d.fila + 1, ycc(yo, ry, by, w))
		d.fila += 2
	} else {
		y := d.canal(t_s + 0.012, 0.088, 320)
		fsep := d.ff(t_s + 0.1007, t_s + 0.1038)
		c := d.canal(t_s + 0.106, 0.044, 160)
		par := if !math.is_nan(fsep) { fsep < 1900 } else { (d.fila & 1) == 0 }
		if par {
			d.r36y = y
			d.r36cr = c
			d.emite(d.fila, ycc(y, c, []f32{}, 320))
		} else {
			if d.r36y.len > 0 && d.r36cr.len > 0 {
				d.emite(d.fila - 1, ycc(d.r36y, d.r36cr, c, 320))
			}
			d.emite(d.fila, ycc(y, d.r36cr, c, 320))
		}
		d.fila++
	}
	d.st_fila = d.fila
}

fn (mut d Decoder) paso_imagen() bool {
	m := d.modo
	if d.fm_now() < d.esperado + d.tol + m.fin + 0.003 {
		return false
	}
	mut t_s := d.busca_sync(d.esperado, d.tol, m.sync, false)
	if math.is_nan(t_s) {
		d.fallos++
		t_s = d.esperado
	} else {
		d.fallos = 0
	}
	if d.fallos > 10 {
		d.on_log('se perdió la señal en la línea ${d.fila}')
		d.termina_imagen(false)
		return true
	}
	d.decodifica(t_s)
	d.esperado = t_s + m.linea
	d.tol = 0.006
	if d.fila >= m.h {
		d.termina_imagen(true)
		return true
	}
	d.fm_drop_before((d.esperado + m.ini - 0.03) * d.fm_fsd)
	return true
}

fn (mut d Decoder) avanza() {
	for _ in 0 .. 100000 {
		seguir := match d.estado {
			.imagen { d.paso_imagen() }
			.bloqueo { d.paso_bloqueo() }
			.buscar { d.paso_buscar() }
		}
		if !seguir {
			break
		}
	}
}

// procesa un bloque de audio (muestras en [-1, 1])
pub fn (mut d Decoder) process(x []f32) {
	mut s2 := 0.0
	for v in x {
		s2 += f64(v) * f64(v)
	}
	d.st_level = math.sqrt(s2 / math.max(1.0, f64(x.len)))
	d.fm_push(x)
	d.avanza()
	d.st_estado = d.estado.str()
	now := d.fm_now()
	d.st_f = if d.st_level > 0.003 { d.ff(now - 0.03, now) } else { math.nan() }
}

// fuerza un modo (sin VIS); nil lo quita
pub fn (mut d Decoder) forzar(m &Mode) {
	d.forzado = unsafe { m }
	if d.estado == .imagen {
		return
	}
	d.estado = if !isnil(m) { Estado.bloqueo } else { Estado.buscar }
	d.scan_t = math.max(0.0, d.fm_now() - 1.0)
}

pub fn (d &Decoder) modo_por_nombre(n string) &Mode {
	for m in d.modos {
		if m.nombre == n {
			return m
		}
	}
	return unsafe { nil }
}
