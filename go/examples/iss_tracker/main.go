// ISS Tracker: la página pide la posición cada 2 s (spkui_emit('pedir')); Go la descarga en una goroutine
// (la ventana nunca se bloquea) y la devuelve con spkui.Eval, que es seguro desde cualquier hilo.
// Ejecutar desde la carpeta go/:   go run ./examples/iss_tracker
package main

import (
	"encoding/json"
	"fmt"
	"net/http"
	"os"
	"sync/atomic"
	"time"

	spkui "github.com/unoudos/spkui/go"
)

const issAPI = "https://api.wheretheiss.at/v1/satellites/25544"

func leerPagina(nombre string) string {
	for _, d := range []string{"../examples/web/", "examples/web/", "../../../examples/web/", "../../examples/web/"} {
		if b, err := os.ReadFile(d + nombre); err == nil {
			return string(b)
		}
	}
	panic("no encuentro examples/web/" + nombre + " (ejecuta desde la carpeta go/)")
}

func descargar() (map[string]any, error) {
	c := http.Client{Timeout: 5 * time.Second}
	r, err := c.Get(issAPI)
	if err != nil {
		return nil, err
	}
	defer r.Body.Close()
	var d struct {
		Latitude, Longitude, Altitude, Velocity float64
		Visibility                              string
	}
	if err := json.NewDecoder(r.Body).Decode(&d); err != nil {
		return nil, err
	}
	return map[string]any{"lat": d.Latitude, "lon": d.Longitude, "alt": d.Altitude, "vel": d.Velocity, "visibility": d.Visibility}, nil
}

func main() {
	html := leerPagina("iss.html")
	var ocupado atomic.Bool
	if err := spkui.OnMessage(func(name, data string) {
		if name != "pedir" || !ocupado.CompareAndSwap(false, true) {
			return
		}
		go func() {
			defer ocupado.Store(false)
			d, err := descargar()
			if err != nil {
				b, _ := json.Marshal(err.Error())
				fmt.Println("[ISS]", err)
				spkui.Eval("window.onIssError(" + string(b) + ")")
				return
			}
			fmt.Printf("[ISS] lat=%.2f lon=%.2f\n", d["lat"], d["lon"])
			b, _ := json.Marshal(d)
			spkui.Eval("window.onIss(" + string(b) + ")")
		}()
	}); err != nil {
		panic(err)
	}
	code, err := spkui.Run(html, spkui.Options{Title: "ISS Tracker", Width: 900, Height: 620})
	fmt.Println("cerrada, código", code, err)
}
