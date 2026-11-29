// Desde la carpeta go:   go run ./examples/ui_contador
// (VSPK_DLL=ruta\vspk.dll si la librería no está junto al ejecutable ni en lib\)
package main

import "github.com/unoudos/vspk/ui"

func main() {
	ui.Window("Contador", 360, 260)
	ui.H1("Contador")
	ui.Bind("n", "Valor: {}")
	ui.Row(func() {
		ui.Button("mas", "+1")
		ui.ButtonA("reset", "Reset", ui.A{"variant": "outlined"})
	})
	ui.State("n", 0)

	n := 0
	ui.OnClick("mas", func() { n++; ui.Set("n", n) })
	ui.OnClick("reset", func() { n = 0; ui.Set("n", n) })

	ui.Run()
}
