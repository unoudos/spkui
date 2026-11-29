"""ISS Tracker: la página pide la posición cada 2 s (vspk_emit('pedir')); Python la descarga y la devuelve con vspk.eval."""
import json, os, sys, threading, urllib.request
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'src'))   # usar el vspk del repo sin instalar
import vspk

ISS_API = "https://api.wheretheiss.at/v1/satellites/25544"
WEB = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'examples', 'web')

def consultar():
    try:
        with urllib.request.urlopen(ISS_API, timeout=5) as r:
            d = json.loads(r.read())
        datos = {"lat": d["latitude"], "lon": d["longitude"], "alt": d["altitude"],
                 "vel": d["velocity"], "visibility": d["visibility"]}
        vspk.eval("window.onIss(%s)" % json.dumps(datos))
        print(f"[ISS] lat={datos['lat']:.2f} lon={datos['lon']:.2f} alt={datos['alt']:.1f}km")
    except Exception as e:
        vspk.eval("window.onIssError(%s)" % json.dumps(str(e)))

def on_msg(name, data):
    if name == "pedir":
        threading.Thread(target=consultar, daemon=True).start()   # sin bloquear la ventana

vspk.on_message(on_msg)
html = open(os.path.join(WEB, "iss.html"), encoding="utf-8").read()
vspk.run(html, title="ISS Tracker", width=900, height=620)
