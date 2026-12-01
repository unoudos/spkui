// Package spkui abre ventanas de escritorio con HTML/CSS/JS (WebView nativo, sin Electron) cargando la
// librería spkui (spkui.dll / libspkui.so / libspkui.dylib) con purego: sin cgo, sin compilador de C.
//
//	spkui.OnMessage(func(name, data string) { spkui.Eval("document.title = 'recibido'") })
//	code, err := spkui.Run(html, spkui.Options{Title: "Demo", Width: 400, Height: 300})
//
// Run bloquea hasta que se cierra la ventana y debe llamarse desde la goroutine principal (este paquete
// fija main() al hilo principal del sistema en su init, como exigen GTK y Cocoa).
// Desde la página, spkui_emit(nombre, datos) llega al callback de OnMessage.
package spkui

import (
	"runtime"
	"sync"
	"unsafe"

	"github.com/ebitengine/purego"
)

// Flags de Options.Flags.
const (
	Devtools    = 1
	Frameless   = 2
	AlwaysOnTop = 4
	NoDmabuf    = 8 // solo Linux: WEBKIT_DISABLE_DMABUF_RENDERER=1 (pantalla en blanco con algunas NVIDIA)
)

// Options de la ventana. Valores a cero → por defecto (800x600, "spkui", carpeta actual).
type Options struct {
	Title   string
	Width   uint32
	Height  uint32
	BaseDir string
	Flags   uint32
}

func init() {
	// GTK, Cocoa y tao quieren el hilo principal: sin esto Go puede mover main() a otro hilo.
	runtime.LockOSThread()
}

var (
	loadOnce sync.Once
	loadErr  error

	fnVersion func() uintptr
	fnSetCb   func(cb, user uintptr)
	fnEval    func(js string) int32
	fnClose   func() int32
	fnRun     func(html, title string, w, h uint32, baseDir string, flags uint32) int32

	cbOnce  sync.Once
	cbPtr   uintptr
	handler func(name, data string)
	hmu     sync.RWMutex
)

func load() error {
	loadOnce.Do(func() {
		path, err := findLib()
		if err != nil {
			loadErr = err
			return
		}
		h, err := openLib(path)
		if err != nil {
			loadErr = err
			return
		}
		purego.RegisterLibFunc(&fnVersion, h, "spkui_version")
		purego.RegisterLibFunc(&fnSetCb, h, "spkui_set_message_callback")
		purego.RegisterLibFunc(&fnEval, h, "spkui_eval")
		purego.RegisterLibFunc(&fnClose, h, "spkui_close")
		purego.RegisterLibFunc(&fnRun, h, "spkui_run_html")
	})
	return loadErr
}

func goString(p uintptr) string {
	if p == 0 {
		return ""
	}
	ptr := unsafe.Pointer(p) //nolint:govet // puntero C recibido por FFI
	n := 0
	for *(*byte)(unsafe.Add(ptr, n)) != 0 {
		n++
	}
	return string(unsafe.Slice((*byte)(ptr), n))
}

// Version de la librería nativa.
func Version() (string, error) {
	if err := load(); err != nil {
		return "", err
	}
	return goString(fnVersion()), nil
}

// OnMessage registra el manejador de los spkui_emit(nombre, datos) de la página (datos = JSON como texto).
// Se llama en el hilo del bucle de la ventana, dentro de Run.
func OnMessage(fn func(name, data string)) error {
	if err := load(); err != nil {
		return err
	}
	hmu.Lock()
	handler = fn
	hmu.Unlock()
	cbOnce.Do(func() { // los callbacks de purego no se liberan: se crea uno solo y se cambia el manejador
		cbPtr = purego.NewCallback(func(name, data, user uintptr) uintptr {
			hmu.RLock()
			h := handler
			hmu.RUnlock()
			if h != nil {
				h(goString(name), goString(data))
			}
			return 0
		})
		fnSetCb(cbPtr, 0)
	})
	return nil
}

// Eval ejecuta JS en la página (seguro desde otras goroutines). Devuelve 0 si fue bien.
func Eval(js string) int {
	if load() != nil {
		return -1
	}
	return int(fnEval(js))
}

// Close pide cerrar la ventana (hace volver a Run).
func Close() int {
	if load() != nil {
		return -1
	}
	return int(fnClose())
}

// Run abre la ventana y NO vuelve hasta que se cierra. Devuelve el código de la librería (0 = bien).
func Run(html string, o Options) (int, error) {
	if err := load(); err != nil {
		return -1, err
	}
	if o.Title == "" {
		o.Title = "spkui"
	}
	if o.BaseDir == "" {
		o.BaseDir = "."
	}
	return int(fnRun(html, o.Title, o.Width, o.Height, o.BaseDir, o.Flags)), nil
}
