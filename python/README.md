# vspk (Python)

Ventanas de escritorio con HTML, CSS y JS desde Python, con el WebView nativo del sistema. La librería nativa va dentro de la wheel.

```python
import vspk

def on_msg(name, data):
    vspk.eval("document.body.append('hola ' + " + repr(name) + ")")

vspk.on_message(on_msg)
vspk.run("<button onclick=\"vspk_emit('clic', {})\">Pulsa</button>", title="Demo", width=400, height=300)
```

`run()` bloquea el hilo principal hasta que se cierra la ventana (como `mainloop()` de tkinter).
Desde la página, `vspk_emit(nombre, datos)` llega al callback de `on_message`.
