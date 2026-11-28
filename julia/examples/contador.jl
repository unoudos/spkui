# Desde la carpeta julia/:   julia --project=. examples/contador.jl
# (VSPK_DLL=ruta\vspk.dll si la librería no está en julia/bin ni en ../target/release)
# Carga Vspk desde ../src: funciona con doble clic / «Abrir con julia.exe» (sin --project=.)
include(joinpath(@__DIR__, "..", "src", "Vspk.jl"))
using .Vspk

n = Ref(0)

on_message() do name, _data
    n[] = name == "mas" ? n[] + 1 : 0
    eval_js("document.getElementById('n').textContent = $(n[])")
end

println(version())
code = run_html("""
<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="vspk_emit('mas', {})">+1</button>
<button onclick="vspk_emit('reset', {})">Reset</button></body>
"""; title = "Contador (vspk en Julia)", width = 360, height = 260)
println("cerrada, código ", code)
