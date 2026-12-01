# spkui (Python)

Ventanas de escritorio con HTML, CSS y JS desde Python, con el WebView nativo del sistema. La librería nativa va dentro de la wheel.

```python
import spkui

def on_msg(name, data):
    spkui.eval("document.body.append('hola ' + " + repr(name) + ")")

spkui.on_message(on_msg)
spkui.run("<button onclick=\"spkui_emit('clic', {})\">Pulsa</button>", title="Demo", width=400, height=300)
```

`run()` bloquea el hilo principal hasta que se cierra la ventana (como `mainloop()` de tkinter).
Desde la página, `spkui_emit(nombre, datos)` llega al callback de `on_message`.
