import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src"))   # usar el spkui del repo sin instalar
"""Receptor de frecuencias (equivalente a demo_ui.c) con spkui.ui."""
import math, random
from spkui import ui

N = 256
freq, gain = 433.9, 40.0
barriendo = False
promediar = False
prom = None          # media móvil exponencial de las últimas pasadas
paso = 0             # el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva de flotantes

def espectro():
    """Un pico en la frecuencia elegida (su altura depende de la ganancia) más ruido; ventana 430–440 MHz."""
    out = []
    for i in range(N):
        f = 430 + 10 * i / (N - 1)
        pico = math.exp(-(((f - freq) / 0.15) ** 2))
        out.append(-90 + gain * 0.5 * pico + random.random() * 4)
    global prom
    if promediar:   # con «Promediar» el ruido baja y el pico se estabiliza
        prom = out if prom is None else [0.8 * a + 0.2 * b for a, b in zip(prom, out)]
        out = prom
    else:
        prom = None
    ui.plot_data("espectro", out)

ui.window("Receptor", 520, 680)
with ui.card():
    ui.h3("Sintonía")
    ui.bind("freq", "Frecuencia: {} MHz", dec=1)
    ui.slider("freq", 430, 440, freq, step=0.1)
    ui.bind("gain", "Ganancia: {} dB", dec=0)
    ui.slider("gain", 0, 100, gain, step=1)
    ui.progress("gain", 0, 100)
with ui.row():
    ui.select("modo", {"fm": "FM", "am": "AM", "usb": "USB"})
    ui.checkbox("avg", "Promediar")
with ui.row():
    ui.bind("estado", "Estado: {}")
ui.state("estado", "listo")
ui.plot("espectro", 200, -100, -30, N)
with ui.row():
    ui.button("barrido", "Barrido")
    ui.button("reset", "Reset", variant="outlined")

@ui.on("ui:ready")
def _(): espectro()

@ui.on("freq")
def _(v):
    global freq
    freq = v
    espectro()

@ui.on("gain")
def _(v):
    global gain
    gain = v
    espectro()

@ui.on("barrido")          # pulsa: empieza a barrer 430→440; otra vez: para
def _():
    global freq, barriendo, paso
    barriendo = not barriendo
    if barriendo:
        paso, freq = 0, 430.0
        ui.every("tick", 40)   # temporizador en la página: llega "tick" cada 40 ms
    else:
        ui.cancel("tick")
    ui.set("estado", "barriendo…" if barriendo else "barrido parado")

@ui.on("tick")
def _():
    global freq, barriendo, paso
    paso += 1
    freq = round(430 + paso * 0.1, 1)
    if paso >= 100:
        freq, barriendo = 440.0, False
        ui.cancel("tick")
        ui.set("estado", "barrido terminado")
    ui.set("freq", freq)
    espectro()

@ui.on("reset")
def _():
    global freq, barriendo, prom
    barriendo = False
    prom = None
    ui.cancel("tick")
    freq = 433.9
    ui.set("freq", freq)
    espectro()

@ui.on("modo")
def _(v): ui.set("estado", f"modo {v}")

@ui.on("avg")
def _(v):
    global promediar, prom
    promediar, prom = bool(v), None
    ui.set("estado", "promediado ON" if v else "promediado OFF")

ui.run()
