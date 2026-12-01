// Módulo spkui para V: abre ventanas de escritorio con HTML/CSS/JS (WebView nativo, sin Electron)
// cargando la librería spkui (spkui.dll / libspkui.so / libspkui.dylib) en tiempo de ejecución con `dl`.
// No necesita compilador de C extra ni enlazar nada: solo que la librería esté a mano.
//
//	lib := spkui.load("")!
//	lib.on_message(fn (name string, data string, user voidptr) { println('${name} ${data}') }, unsafe { nil })
//	code := lib.run('<h1>hola</h1>', spkui.Options{ title: 'Demo', width: 400, height: 300 })!
//
// run() bloquea hasta que se cierra la ventana y debe llamarse desde el hilo principal.
// Desde la página, spkui_emit(nombre, datos) llega al manejador de on_message (datos = JSON como texto).
module spkui

import crypto.sha256
import dl
import net.http
import os

// Flags de Options.flags.
pub const devtools = u32(1)
pub const frameless = u32(2)
pub const always_on_top = u32(4)
pub const no_dmabuf = u32(8) // solo Linux: WEBKIT_DISABLE_DMABUF_RENDERER=1 (pantalla en blanco con algunas NVIDIA)

// Códigos de retorno de la librería.
pub const ok = 0
pub const e_no_window = -1
pub const e_null_arg = -2
pub const e_lock = -3
pub const e_create = -4
pub const e_panic = -5

// Options de la ventana.
pub struct Options {
pub:
	title    string = 'spkui'
	width    u32    = 800
	height   u32    = 600
	base_dir string = '.' // carpeta desde la que se sirven los recursos relativos
	flags    u32
}

// Manejador de los spkui_emit(nombre, datos) de la página.
pub type MessageFn = fn (name string, data string, user voidptr)

type MsgCb = fn (&char, &char, voidptr)

struct Hook {
	f    MessageFn = unsafe { nil }
	user voidptr
}

fn trampoline(name &char, data &char, user voidptr) {
	unsafe {
		h := &Hook(user)
		if !isnil(h) && !isnil(h.f) {
			h.f(cstring_to_vstring(name), cstring_to_vstring(data), h.user)
		}
	}
}

// Lib es la librería cargada.
pub struct Lib {
pub:
	path string
mut:
	handle     voidptr
	hook       &Hook = unsafe { nil } // debe vivir mientras la librería pueda llamar al callback
	f_version  fn () &char                              = unsafe { nil }
	f_set_cb   fn (MsgCb, voidptr)                      = unsafe { nil }
	f_eval     fn (&char) int                           = unsafe { nil }
	f_close    fn () int                                = unsafe { nil }
	f_run      fn (&char, &char, u32, u32, &char, u32) int = unsafe { nil }
	f_open     fn (&char, u32) int                      = unsafe { nil }
	f_open_cfg fn (&char) int                           = unsafe { nil }
}

fn lib_name() string {
	$if windows {
		return 'spkui.dll'
	} $else $if macos {
		return 'libspkui.dylib'
	} $else {
		return 'libspkui.so'
	}
}

// find_lib busca la librería: SPKUI_DLL, junto al ejecutable, ./lib, o ../target/release (desarrollo).
fn find_lib() !string {
	name := lib_name()
	mut cands := [os.getenv('SPKUI_DLL')]
	d := os.dir(os.executable())
	cands << os.join_path(d, name)
	cands << os.join_path(d, 'lib', name)
	cands << os.join_path('lib', name)
	cands << os.join_path('..', 'target', 'release', name)
	cands << os.join_path('..', '..', 'target', 'release', name)
	cands << os.join_path('..', '..', '..', 'target', 'release', name)
	cands << os.getenv('VSPK_DLL') // alias antiguo: el último, por si apunta a una librería vieja
	for c in cands {
		if c != '' && os.is_file(c) {
			return c
		}
	}
	return download_lib(name) // última opción: bajarla de la release de GitHub (SPKUI_NO_DOWNLOAD=1 lo desactiva)
}

// lib_version es la versión de la librería nativa que se descarga (tag vX de la release de GitHub).
pub const lib_version = '0.2.0-beta.1'

// download_lib baja la librería de la release de GitHub de esta versión, verifica su SHA256 y la deja en la caché del usuario.
fn download_lib(name string) !string {
	if os.getenv('SPKUI_NO_DOWNLOAD') != '' {
		return error('no encuentro ${name}; define SPKUI_DLL=ruta (la descarga automática está desactivada)')
	}
	os_name := $if windows { 'windows' } $else $if macos { 'macos' } $else { 'linux' }
	ext := $if windows { 'dll' } $else $if macos { 'dylib' } $else { 'so' }
	arch := if os.uname().machine in ['arm64', 'aarch64'] { 'arm64' } else { 'x64' }
	asset := 'spkui-${os_name}-${arch}.${ext}'
	mut home := os.getenv('SPKUI_HOME')
	if home == '' {
		home = $if windows {
			os.join_path(os.getenv_opt('LOCALAPPDATA') or { os.temp_dir() }, 'spkui')
		} $else {
			os.join_path(os.getenv_opt('XDG_CACHE_HOME') or { os.join_path(os.home_dir(), '.cache') }, 'spkui')
		}
	}
	dir := os.join_path(home, lib_version)
	dest := os.join_path(dir, name)
	if os.is_file(dest) {
		return dest
	}
	os.mkdir_all(dir)!
	mut base := os.getenv('SPKUI_RELEASE_URL')
	if base == '' {
		base = 'https://github.com/unoudos/spkui/releases/download/v${lib_version}/'
	}
	if !base.ends_with('/') {
		base += '/'
	}
	sums := http.get_text(base + 'SHA256SUMS')
	mut want := ''
	for ln in sums.split('\n') {
		f := ln.trim_space().fields()
		if f.len >= 2 && f[1].trim_left('*') == asset {
			want = f[0].to_lower()
			break
		}
	}
	if want == '' {
		return error('SHA256SUMS de la release v${lib_version} no incluye ${asset}')
	}
	tmp := dest + '.part'
	http.download_file(base + asset, tmp)!
	data := os.read_bytes(tmp)!
	if sha256.sum(data).hex() != want {
		os.rm(tmp) or {}
		return error('SHA256 de ${asset} no coincide: descarga rechazada')
	}
	os.mv(tmp, dest)!
	return dest
}

// load carga la librería (path vacío = búsqueda automática).
pub fn load(path string) !&Lib {
	p := if path == '' { find_lib()! } else { path }
	h := dl.open_opt(p, dl.rtld_now)!
	mut l := &Lib{
		path:   p
		handle: h
	}
	unsafe {
		l.f_version = dl.sym_opt(h, 'spkui_version')!
		l.f_set_cb = dl.sym_opt(h, 'spkui_set_message_callback')!
		l.f_eval = dl.sym_opt(h, 'spkui_eval')!
		l.f_close = dl.sym_opt(h, 'spkui_close')!
		l.f_run = dl.sym_opt(h, 'spkui_run_html')!
		l.f_open = dl.sym_opt(h, 'spkui_open')!
		l.f_open_cfg = dl.sym_opt(h, 'spkui_open_config')!
	}
	return l
}

// version de la librería nativa.
pub fn (l &Lib) version() string {
	return unsafe { cstring_to_vstring(l.f_version()) }
}

// on_message registra el manejador de los spkui_emit de la página. Se llama en el hilo del bucle
// de la ventana, dentro de run(). `user` se devuelve tal cual al manejador.
pub fn (mut l Lib) on_message(f MessageFn, user voidptr) {
	l.hook = &Hook{
		f:    f
		user: user
	}
	l.f_set_cb(trampoline, voidptr(l.hook))
}

// clear_message quita el manejador.
pub fn (mut l Lib) clear_message() {
	l.f_set_cb(unsafe { nil }, unsafe { nil })
	l.hook = unsafe { nil }
}

// eval ejecuta JS en la página (seguro desde otros hilos). Devuelve 0 si fue bien.
pub fn (l &Lib) eval(js string) int {
	return l.f_eval(js.str)
}

// close pide cerrar la ventana (hace volver a run).
pub fn (l &Lib) close() int {
	return l.f_close()
}

// run abre la ventana con `html` y NO vuelve hasta que se cierra. Devuelve el código de la librería (0 = bien).
pub fn (l &Lib) run(html string, o Options) !int {
	r := l.f_run(html.str, o.title.str, o.width, o.height, o.base_dir.str, o.flags)
	return r
}

// open abre un .htv/.spk/.wsk en este proceso; bloquea.
pub fn (l &Lib) open(path string, flags u32) int {
	return l.f_open(path.str, flags)
}

// open_config es como `spkui --config x.json`; bloquea.
pub fn (l &Lib) open_config(config_json string) int {
	return l.f_open_cfg(config_json.str)
}

// unload descarga la librería.
pub fn (mut l Lib) unload() {
	if !isnil(l.handle) {
		dl.close(l.handle)
		l.handle = unsafe { nil }
	}
}
