// Receptor de frecuencias (equivalente a demo_ui.c) con spkui/ui.   go run ./examples/ui_frecuencias
package main

import (
	"fmt"
	"math"
	"math/rand"

	"github.com/unoudos/spkui/go/ui"
)

const N = 256

var (
	freq      = 433.9
	gain      = 40.0
	barriendo = false
	promediar = false   // con «Promediar» el ruido baja y el pico se estabiliza
	prom      []float64 // media móvil exponencial de las últimas pasadas
	paso      = 0       // el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva
)

// Un pico en la frecuencia elegida (su altura depende de la ganancia) más ruido; ventana 430–440 MHz.
func espectro() {
	out := make([]float64, N)
	for i := range out {
		f := 430 + 10*float64(i)/(N-1)
		pico := math.Exp(-math.Pow((f-freq)/0.15, 2))
		out[i] = -90 + gain*0.5*pico + rand.Float64()*4
	}
	if promediar {
		if prom == nil {
			prom = append([]float64(nil), out...)
		} else {
			for i := range out {
				prom[i] = 0.8*prom[i] + 0.2*out[i]
			}
		}
		out = prom
	} else {
		prom = nil
	}
	ui.PlotData("espectro", out)
}

func main() {
	ui.Window("Receptor", 520, 680)
	ui.Card(func() {
		ui.H3("Sintonía")
		ui.BindDec("freq", "Frecuencia: {} MHz", 1)
		ui.Slider("freq", 430, 440, freq, 0.1)
		ui.BindDec("gain", "Ganancia: {} dB", 0)
		ui.Slider("gain", 0, 100, gain, 1)
		ui.Progress("gain", 0, 100)
	})
	ui.Row(func() {
		ui.Select("modo", "fm=FM|am=AM|usb=USB", "")
		ui.Checkbox("avg", "Promediar", false)
	})
	ui.Row(func() { ui.Bind("estado", "Estado: {}") })
	ui.State("estado", "listo")
	ui.Plot("espectro", 200, -100, -30, N)
	ui.Row(func() {
		ui.Button("barrido", "Barrido")
		ui.ButtonA("reset", "Reset", ui.A{"variant": "outlined"})
	})

	ui.OnReady(espectro)
	ui.On("freq", func(v any) { freq = ui.Num(v); espectro() })
	ui.On("gain", func(v any) { gain = ui.Num(v); espectro() })

	ui.OnClick("barrido", func() { // pulsa: empieza a barrer 430→440; otra vez: para
		barriendo = !barriendo
		if barriendo {
			paso, freq = 0, 430
			ui.Every("tick", 40) // temporizador en la página: llega "tick" cada 40 ms
			ui.Set("estado", "barriendo…")
		} else {
			ui.Cancel("tick")
			ui.Set("estado", "barrido parado")
		}
	})

	ui.OnClick("tick", func() {
		paso++
		freq = math.Round((430+float64(paso)*0.1)*10) / 10
		if paso >= 100 {
			freq, barriendo = 440, false
			ui.Cancel("tick")
			ui.Set("estado", "barrido terminado")
		}
		ui.Set("freq", freq)
		espectro()
	})

	ui.OnClick("reset", func() {
		barriendo = false
		prom = nil
		ui.Cancel("tick")
		freq = 433.9
		ui.Set("freq", freq)
		espectro()
	})

	ui.On("modo", func(v any) { ui.Set("estado", "modo "+ui.Str(v)) })
	ui.On("avg", func(v any) {
		promediar, prom = ui.Bool(v), nil
		if ui.Bool(v) {
			ui.Set("estado", "promediado ON")
		} else {
			ui.Set("estado", "promediado OFF")
		}
	})

	if code, err := ui.Run(); err != nil {
		fmt.Println("error:", err)
	} else if code != 0 {
		fmt.Println("código", code)
	}
}
