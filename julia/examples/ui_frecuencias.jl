# Receptor de frecuencias (equivalente a demo_ui.c) con Ui.jl.   julia examples/ui_frecuencias.jl
include(joinpath(@__DIR__, "..", "src", "Ui.jl"))
using .Ui

const N = 256
freq, gain, barriendo = 433.9, 40.0, false
promediar, prom, paso = false, nothing, 0   # el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva

# Un pico en la frecuencia elegida (su altura depende de la ganancia) más ruido; ventana 430–440 MHz.
function espectro()
    out = [-90 + gain * 0.5 * exp(-(((430 + 10 * (i - 1) / (N - 1) - freq) / 0.15)^2)) + rand() * 4 for i in 1:N]
    if promediar        # con «Promediar» el ruido baja y el pico se estabiliza
        global prom = prom === nothing ? out : 0.8 .* prom .+ 0.2 .* out
        out = prom
    else
        global prom = nothing
    end
    plot_data("espectro", out)
end

window("Receptor", 520, 680)
card() do
    h3("Sintonía")
    bind_text("freq", "Frecuencia: {} MHz"; dec = 1)
    slider("freq", 430, 440; value = freq, step = 0.1)
    bind_text("gain", "Ganancia: {} dB"; dec = 0)
    slider("gain", 0, 100; value = gain, step = 1)
    progress("gain"; min = 0, max = 100)
end
row() do
    select("modo", ["fm" => "FM", "am" => "AM", "usb" => "USB"])
    checkbox("avg", "Promediar")
end
row() do
    bind_text("estado", "Estado: {}")
end
state("estado", "listo")
plot("espectro"; height = 200, ymin = -100, ymax = -30, points = N)
row() do
    button("barrido", "Barrido")
    button("reset", "Reset"; variant = "outlined")
end

on("ui:ready") do; espectro(); end

on("freq") do v
    global freq = v
    espectro()
end

on("gain") do v
    global gain = v
    espectro()
end

on("barrido") do            # pulsa: empieza a barrer 430→440; otra vez: para
    global barriendo = !barriendo
    if barriendo
        global paso, freq = 0, 430.0
        every("tick", 40)   # temporizador en la página: llega "tick" cada 40 ms
    else
        cancel("tick")
    end
    set("estado", barriendo ? "barriendo…" : "barrido parado")
end

on("tick") do
    global paso += 1
    global freq = round(430 + paso * 0.1; digits = 1)
    if paso >= 100
        global freq, barriendo = 440.0, false
        cancel("tick")
        set("estado", "barrido terminado")
    end
    set("freq", freq)
    espectro()
end

on("reset") do
    global barriendo = false
    global prom = nothing
    cancel("tick")
    global freq = 433.9
    set("freq", freq)
    espectro()
end

on("modo") do v; set("estado", "modo $v"); end
on("avg")  do v
    global promediar, prom = v, nothing
    set("estado", v ? "promediado ON" : "promediado OFF")
end

run_ui()
