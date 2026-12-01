"""Pronóstico del tiempo (Málaga): Python descarga el XML de tutiempo.net y lo envía a la página con spkui.eval."""
import json, os, sys, threading, urllib.request
import xml.etree.ElementTree as ET
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'src'))   # usar el spkui del repo sin instalar
import spkui

XML_URL = "http://xml.tutiempo.net/xml/3589.xml"
WEB = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'examples', 'web')

def icono(ico, base):
    ico = ico.strip().removesuffix(".svg").removesuffix(".png")
    return ico if ico.startswith("http") else base + ico + ".png"

def cargar():
    try:
        with urllib.request.urlopen(XML_URL, timeout=10) as r:
            root = ET.parse(r).getroot()
        dias, horas = root.findall("pronostico_dias/dia"), root.findall("pronostico_horas/hora")
        d = dias[0]
        datos = {
            "ciudad": root.findtext("localidad/nombre") or "", "fecha": d.findtext("fecha_larga") or "--",
            "temp": (horas[0].findtext("temperatura") if horas else None) or "N/A",
            "max": d.findtext("temp_maxima"), "min": d.findtext("temp_minima"), "humedad": d.findtext("humedad"),
            "viento": d.findtext("viento"), "dir": d.findtext("dir_viento"),
            "icono": icono(d.findtext("icono") or "", "https://v5i.tutiempo.net/wi/01/50/"),
            "luna": icono(d.findtext("ico_fase_luna") or "", "https://v5i.tutiempo.net/wmi/01/"),
        }
        spkui.eval("window.onTiempo(%s)" % json.dumps(datos))
    except Exception as e:
        spkui.eval("window.onTiempoError(%s)" % json.dumps(str(e)))

def on_msg(name, data):
    if name == "actualizar":
        threading.Thread(target=cargar, daemon=True).start()   # sin bloquear la ventana

spkui.on_message(on_msg)
threading.Timer(1.0, cargar).start()   # carga inicial cuando la página ya está lista
html = open(os.path.join(WEB, "tiempo.html"), encoding="utf-8").read()
spkui.run(html, title="Pronóstico del Tiempo - Málaga", width=450, height=560)
