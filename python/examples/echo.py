"""Canal página <-> Python: la página emite eventos con spkui_emit y Python contesta con spkui.eval."""
import json, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'src'))   # usar el spkui del repo sin instalar
import spkui

WEB = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'examples', 'web')

def on_msg(name, data):
    payload = json.loads(data or "{}")
    print(f"[Python] {name}: {payload}")
    if name == "texto":
        resp = f"Eco: {str(payload.get('valor', '')).upper()}"
    else:
        resp = f"Recibí {name}"
    spkui.eval("window.onHost(%s)" % json.dumps({"respuesta": resp}))

spkui.on_message(on_msg)
html = open(os.path.join(WEB, "echo.html"), encoding="utf-8").read()
print("cerrada, código", spkui.run(html, title="Canal página <-> Python", width=500, height=400))
