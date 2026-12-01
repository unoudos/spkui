// Canal página <-> Go: la página emite con spkui_emit y Go contesta con spkui.Eval.
// Ejecutar desde la carpeta go/:   go run ./examples/echo
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"strings"

	spkui "github.com/unoudos/spkui/go"
)

func leerPagina(nombre string) string {
	for _, d := range []string{"../examples/web/", "examples/web/", "../../../examples/web/", "../../examples/web/"} {
		if b, err := os.ReadFile(d + nombre); err == nil {
			return string(b)
		}
	}
	panic("no encuentro examples/web/" + nombre + " (ejecuta desde la carpeta go/)")
}

func main() {
	html := leerPagina("echo.html")
	if err := spkui.OnMessage(func(name, data string) {
		var p map[string]any
		_ = json.Unmarshal([]byte(data), &p)
		fmt.Printf("[Go] %s: %s\n", name, data)
		resp := "Recibí " + name
		if name == "texto" {
			v, _ := p["valor"].(string)
			resp = "Eco: " + strings.ToUpper(v)
		}
		b, _ := json.Marshal(map[string]string{"respuesta": resp})
		spkui.Eval("window.onHost(" + string(b) + ")")
	}); err != nil {
		panic(err)
	}
	code, err := spkui.Run(html, spkui.Options{Title: "Canal página <-> Go", Width: 500, Height: 400})
	fmt.Println("cerrada, código", code, err)
}
