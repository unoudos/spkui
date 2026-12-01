# Desde la carpeta julia/:   julia examples/ui_contador.jl
# (SPKUI_DLL=ruta\spkui.dll si la librería no está en julia/bin ni en ../target/release)
include(joinpath(@__DIR__, "..", "src", "Ui.jl"))
using .Ui

window("Contador", 360, 260)
h1("Contador")
bind_text("n", "Valor: {}")
row() do
    button("mas", "+1")
    button("reset", "Reset"; variant = "outlined")
end
state("n", 0)

n = Ref(0)
on("mas")   do; n[] += 1; set("n", n[]); end
on("reset") do; n[] = 0;  set("n", n[]); end

run_ui()
