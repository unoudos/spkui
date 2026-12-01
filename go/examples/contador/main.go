package main

import (
	"fmt"

	spkui "github.com/unoudos/spkui/go"
)

const html = `<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="spkui_emit('mas', {})">+1</button>
<button onclick="spkui_emit('reset', {})">Reset</button>
</body>`

func main() {
	n := 0
	if err := spkui.OnMessage(func(name, data string) {
		if name == "mas" {
			n++
		} else {
			n = 0
		}
		spkui.Eval(fmt.Sprintf("document.getElementById('n').textContent = %d", n))
	}); err != nil {
		panic(err)
	}
	code, err := spkui.Run(html, spkui.Options{Title: "Contador (spkui en Go)", Width: 360, Height: 260})
	fmt.Println("cerrada, código", code, err)
}
