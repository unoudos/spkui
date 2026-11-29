import vspk

n = 0
HTML = """<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="vspk_emit('mas', {})">+1</button>
<button onclick="vspk_emit('reset', {})">Reset</button>
</body>"""

def on_msg(name, data):
    global n
    n = n + 1 if name == "mas" else 0
    vspk.eval(f"document.getElementById('n').textContent = {n}")

print(vspk.version())
vspk.on_message(on_msg)
print("cerrada, código", vspk.run(HTML, title="Contador (vspk como DLL)", width=360, height=260))
