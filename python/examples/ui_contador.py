import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src"))   # usar el spkui del repo sin instalar
from spkui import ui

n = 0
ui.window("Contador", 360, 260)
ui.h1("Contador")
ui.bind("n", "Valor: {}")
with ui.row():
    ui.button("mas", "+1")
    ui.button("reset", "Reset", variant="outlined")
ui.state("n", 0)

@ui.on("mas")
def _():
    global n
    n += 1
    ui.set("n", n)

@ui.on("reset")
def _():
    global n
    n = 0
    ui.set("n", n)

ui.run()
