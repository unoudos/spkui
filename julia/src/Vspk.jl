"""
    Vspk

Ventanas de escritorio con HTML/CSS/JS desde Julia (WebView nativo). Sin vspk.exe, sin servidor HTTP.

    using Vspk
    on_message((name, data) -> println(name, " ", data))
    run_html("<h1>Hola</h1>"; title = "Demo", width = 400, height = 300)   # bloquea hasta cerrar (hilo principal)

Desde la página:  `vspk_emit("clic", {n: 1})`  →  `on_message` recibe `("clic", "{\\"n\\":1}")`
Desde Julia:      `eval_js("document.title = 'x'")`   (también desde dentro de `on_message`)
"""
module Vspk

using Libdl

export on_message, eval_js, run_html, open_file, close_window, version,
       DEVTOOLS, FRAMELESS, ALWAYS_ON_TOP, NO_DMABUF

const DEVTOOLS = 1; const FRAMELESS = 2; const ALWAYS_ON_TOP = 4
const NO_DMABUF = 8   # solo Linux: pantalla en blanco con algunas NVIDIA

const _handle = Ref{Ptr{Cvoid}}(C_NULL)
const _handler = Ref{Any}(nothing)      # función de usuario (nombre, datos)
const _cb = Ref{Ptr{Cvoid}}(C_NULL)     # puntero C del callback; vive mientras viva el módulo

function _libname()
    Sys.iswindows() ? "vspk.dll" : Sys.isapple() ? "libvspk.dylib" : "libvspk.so"
end

function _find()
    name = _libname()
    cands = String[]
    haskey(ENV, "VSPK_DLL") && push!(cands, ENV["VSPK_DLL"])
    append!(cands, [joinpath(@__DIR__, "..", "bin", name),
                    joinpath(@__DIR__, "..", "..", "target", "release", name)])   # desarrollo: cargo build
    Sys.iswindows() && append!(cands, [joinpath(d, name) for d in (raw"C:\spork", raw"C:\spork_studio")])   # instalación habitual
    for c in cands
        isfile(c) && return abspath(c)
    end
    error("No encuentro $name. Pon VSPK_DLL=ruta, o copia la librería a julia/bin/ (o a C:\\spork)")
end

function _lib()
    if _handle[] == C_NULL
        _handle[] = dlopen(_find())
    end
    _handle[]
end

_sym(name::Symbol) = dlsym(_lib(), name)

"Versión de la librería nativa."
version() = unsafe_string(ccall(_sym(:vspk_version), Cstring, ()))

# Se llama desde el hilo de la ventana (el mismo que llamó a run_html): una excepción no puede cruzar a C.
function _dispatch(n::Ptr{UInt8}, d::Ptr{UInt8}, ::Ptr{Cvoid})::Cvoid
    try
        f = _handler[]
        f === nothing || f(unsafe_string(n), unsafe_string(d))
    catch e
        @error "vspk: error en on_message" exception = (e, catch_backtrace())
    end
    return nothing
end

"""
    on_message(f)

Registra `f(nombre::String, datos::String)` para los `vspk_emit(nombre, datos)` de la página (datos = JSON como texto).
"""
function on_message(f)
    _handler[] = f
    _cb[] = @cfunction(_dispatch, Cvoid, (Ptr{UInt8}, Ptr{UInt8}, Ptr{Cvoid}))
    ccall(_sym(:vspk_set_message_callback), Cvoid, (Ptr{Cvoid}, Ptr{Cvoid}), _cb[], C_NULL)
    return nothing
end

"Ejecuta JS en la página. 0 = ok; negativo = no hay ventana abierta."
eval_js(js::AbstractString) = Int(ccall(_sym(:vspk_eval), Cint, (Cstring,), js))

"Pide cerrar la ventana (hace volver a `run_html`)."
close_window() = Int(ccall(_sym(:vspk_close), Cint, ()))

"""
    run_html(html; title="vspk", width=800, height=600, base_dir=".", flags=0)

Abre la ventana y NO vuelve hasta que se cierra. Llamar desde el hilo principal.
"""
function run_html(html::AbstractString; title = "vspk", width = 800, height = 600, base_dir = ".", flags = 0)
    Int(ccall(_sym(:vspk_run_html), Cint,
              (Cstring, Cstring, Cuint, Cuint, Cstring, Cuint),
              html, title, width, height, base_dir, flags))
end

"""
    open_file(path; flags=0)

Abre un `.htv` / `.spk` / `.wsk` en este proceso (sin vspk.exe) y NO vuelve hasta que se cierra.
Si el archivo trae código Spork hace falta spork.exe en el PATH o `SPORK_EXE=ruta`.
"""
open_file(path::AbstractString; flags = 0) =
    Int(ccall(_sym(:vspk_open), Cint, (Cstring, Cuint), abspath(path), flags))

end # module
