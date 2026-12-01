# Fórmulas en una ventana con Julia + spkui.
#   Escribes una expresión de Julia en x  →  Julia la convierte a LaTeX (se dibuja con KaTeX) y calcula la gráfica.
#   Además hay un editor de LaTeX libre con vista previa en vivo.
# Desde la carpeta julia/:   julia --project=. examples/formulas.jl
# (SPKUI_DLL=ruta\spkui.dll si la librería no está en julia/bin ni en ../target/release)
# KaTeX se carga de internet (jsdelivr); sin conexión se muestra el LaTeX en texto.
# Ojo: la expresión se EVALÚA como código Julia en tu máquina — úsalo solo con lo que escribes tú.
# Carga Spkui desde ../src: funciona con doble clic / «Abrir con julia.exe» (sin --project=.)
include(joinpath(@__DIR__, "..", "src", "Spkui.jl"))
using .Spkui

# ---------- Julia → LaTeX ----------
num(x) = x isa Integer || isinteger(x) ? string(Int(x)) : string(round(x; sigdigits = 6))
isop(e, ops) = e isa Expr && e.head == :call && e.args[1] in ops
par(e, ops) = isop(e, ops) ? "\\left(" * tl(e) * "\\right)" : tl(e)
const FN = Dict(:sin => "\\sin", :cos => "\\cos", :tan => "\\tan", :asin => "\\arcsin",
                :acos => "\\arccos", :atan => "\\arctan", :sinh => "\\sinh", :cosh => "\\cosh",
                :tanh => "\\tanh", :log10 => "\\log_{10}", :log2 => "\\log_{2}")

function tl(ex)
    ex isa Number && return num(ex)
    ex === :pi && return "\\pi"
    ex isa Symbol && return string(ex)
    (ex isa Expr && ex.head == :call) || return string(ex)
    f, a = ex.args[1], ex.args[2:end]
    if f == :+;     return join(tl.(a), " + ")
    elseif f == :-
        length(a) == 1 && return "-" * par(a[1], (:+, :-))
        return tl(a[1]) * " - " * par(a[2], (:+, :-))
    elseif f == :*
        ps = [par(e, (:+, :-)) for e in a]
        out = ps[1]
        for i in 2:length(ps)
            out *= (a[i-1] isa Number && a[i] isa Number) ? " \\cdot " : " "
            out *= ps[i]
        end
        return out
    elseif f == :/; return "\\frac{" * tl(a[1]) * "}{" * tl(a[2]) * "}"
    elseif f == :^; return "{" * par(a[1], (:+, :-, :*, :/, :^)) * "}^{" * tl(a[2]) * "}"
    elseif f == :sqrt; return "\\sqrt{" * tl(a[1]) * "}"
    elseif f == :exp;  return "e^{" * tl(a[1]) * "}"
    elseif f == :abs;  return "\\left|" * tl(a[1]) * "\\right|"
    elseif f == :log;  return "\\ln\\left(" * tl(a[1]) * "\\right)"
    elseif haskey(FN, f); return FN[f] * "\\left(" * tl(a[1]) * "\\right)"
    end
    return "\\mathrm{" * string(f) * "}\\left(" * join(tl.(a), ", ") * "\\right)"
end

# ---------- codificación % para pasar textos con comodidad entre JS y Julia ----------
function pdec(s)
    u = codeunits(s); out = UInt8[]; i = 1
    while i <= length(u)
        if u[i] == UInt8('%') && i + 2 <= length(u)
            push!(out, parse(UInt8, String(u[i+1:i+2]); base = 16)); i += 3
        else
            push!(out, u[i]); i += 1
        end
    end
    String(out)
end
function penc(s)
    io = IOBuffer()
    for b in codeunits(s)
        if (UInt8('a') <= b <= UInt8('z')) || (UInt8('A') <= b <= UInt8('Z')) || (UInt8('0') <= b <= UInt8('9'))
            write(io, b)
        else
            write(io, '%', uppercase(string(b; base = 16, pad = 2)))
        end
    end
    String(take!(io))
end
field(d, k) = (m = match(Regex("\"$k\":\"([^\"]*)\""), d); m === nothing ? "" : pdec(m.captures[1]))

# ---------- cálculo ----------
function calc(data)
    expr = field(data, "e"); a = parse(Float64, field(data, "a")); b = parse(Float64, field(data, "b"))
    latex = ""; csv = ""; err = ""
    try
        ex = Meta.parse(expr)
        latex = "f(x) = " * tl(ex)
        f = Core.eval(Main, :(x -> $ex))
        n = 600
        ys = map(range(a, b; length = n)) do x
            y = try Float64(Base.invokelatest(f, x)) catch; NaN end
            isfinite(y) ? string(y) : "nan"
        end
        csv = join(ys, ",")
    catch e
        err = sprint(showerror, e)
    end
    eval_js("window.vres('" * penc(latex) * "','" * penc(csv) * "','" * penc(err) * "')")
end

on_message() do name, data
    name == "calc" && calc(data)
end

println(version())
code = run_html(raw"""
<!doctype html><meta charset=utf-8>
<link rel=stylesheet href="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.css">
<script src="https://cdn.jsdelivr.net/npm/katex@0.16.11/dist/katex.min.js"></script>
<style>
 body{font:15px system-ui,sans-serif;margin:0;background:#12151c;color:#dde3ee;padding:18px}
 h1{font-size:20px;margin:0 0 2px;color:#8ab4ff} .s{color:#8a93a6;margin-bottom:14px}
 input,textarea,select,button{font:15px Consolas,monospace;background:#1b2030;color:#dde3ee;border:1px solid #333b52;border-radius:5px;padding:6px 8px}
 button{cursor:pointer;font-family:inherit} button:hover{border-color:#8ab4ff}
 .row{display:flex;gap:8px;align-items:center;margin:8px 0;flex-wrap:wrap}
 .box{background:#0d1017;border:1px solid #2a3147;border-radius:6px;padding:12px;min-height:44px;overflow-x:auto;font-size:20px}
 canvas{width:100%;height:300px;background:#0d1017;border:1px solid #2a3147;border-radius:6px;display:block}
 .err{color:#ff7b7b;white-space:pre-wrap;font:13px Consolas,monospace} .lbl{color:#8a93a6;margin:14px 0 4px}
</style>
<h1>Fórmulas · Julia + spkui</h1>
<div class=s>Escribe una expresión de Julia en <b>x</b>: Julia la pasa a LaTeX y calcula la gráfica.</div>
<div class=row>
  <b>f(x) =</b><input id=e size=34 value="sin(x)/x">
  <select id=ej><option value="">ejemplos…</option>
   <option>sin(x)/x</option><option>x^2 - 3*x + 2</option><option>exp(-x^2/2)/sqrt(2*pi)</option>
   <option>1/(1+exp(-x))</option><option>sqrt(abs(x))*cos(3*x)</option><option>(x^3 - x)/(x^2 + 1)</option></select>
  x de <input id=a size=4 value="-10"> a <input id=b size=4 value="10"> <button id=go>Calcular</button>
</div>
<div class=box id=tex></div>
<div class=err id=err></div>
<canvas id=cv></canvas>

<div class=lbl>Editor de LaTeX libre (vista previa en vivo)</div>
<div class=row><textarea id=ltx rows=2 cols=60>e^{i\pi} + 1 = 0, \qquad \int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}</textarea>
 <button data-t="\sum_{k=1}^{n} k = \frac{n(n+1)}{2}">Σ</button>
 <button data-t="x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}">cuadrática</button>
 <button data-t="\nabla \times \vec{E} = -\frac{\partial \vec{B}}{\partial t}">Maxwell</button></div>
<div class=box id=prev></div>
<script>
 const $=id=>document.getElementById(id), dec=decodeURIComponent, enc=encodeURIComponent;
 function render(el,tex){
   if(window.katex){try{katex.render(tex,el,{displayMode:true,throwOnError:false})}catch(e){el.textContent=tex}}
   else el.textContent=tex+'   (sin KaTeX: ¿hay internet?)';
 }
 function go(){ $('err').textContent=''; spkui_emit('calc',{e:enc($('e').value),a:enc($('a').value),b:enc($('b').value)}) }
 let xs=null;
 window.vres=(l,c,er)=>{
   l=dec(l);c=dec(c);er=dec(er);
   $('err').textContent=er; if(l)render($('tex'),l);
   if(!c){plot([]);return}
   plot(c.split(',').map(Number));
 };
 function plot(ys){
   const cv=$('cv'),r=devicePixelRatio||1,W=cv.width=cv.clientWidth*r,H=cv.height=cv.clientHeight*r,g=cv.getContext('2d');
   g.clearRect(0,0,W,H); if(!ys.length)return;
   const a=+$('a').value,b=+$('b').value,f=ys.filter(Number.isFinite);
   if(!f.length)return;
   let lo=Math.min(...f),hi=Math.max(...f); if(lo===hi){lo-=1;hi+=1}
   const pad=(hi-lo)*.08;lo-=pad;hi+=pad; lo=Math.max(lo,-1e6);hi=Math.min(hi,1e6);
   const X=x=>(x-a)/(b-a)*(W-60*r)+50*r, Y=y=>H-20*r-(y-lo)/(hi-lo)*(H-40*r);
   g.strokeStyle='#2a3147';g.fillStyle='#8a93a6';g.font=(11*r)+'px sans-serif';g.lineWidth=1;
   for(let i=0;i<=8;i++){const x=a+(b-a)*i/8;g.beginPath();g.moveTo(X(x),10*r);g.lineTo(X(x),H-20*r);g.stroke();g.fillText(x.toFixed(1),X(x)-12*r,H-6*r)}
   for(let i=0;i<=5;i++){const y=lo+(hi-lo)*i/5;g.beginPath();g.moveTo(50*r,Y(y));g.lineTo(W-10*r,Y(y));g.stroke();g.fillText(y.toPrecision(3),2*r,Y(y)+4*r)}
   if(lo<0&&hi>0){g.strokeStyle='#4b5678';g.beginPath();g.moveTo(50*r,Y(0));g.lineTo(W-10*r,Y(0));g.stroke()}
   g.strokeStyle='#ffc857';g.lineWidth=2*r;g.beginPath();let pen=false;
   ys.forEach((y,i)=>{const x=a+(b-a)*i/(ys.length-1);
     if(!Number.isFinite(y)||y<lo||y>hi){pen=false;return}
     pen?g.lineTo(X(x),Y(y)):g.moveTo(X(x),Y(y));pen=true});
   g.stroke();
 }
 $('go').onclick=go; $('e').onkeydown=e=>{if(e.key==='Enter')go()};
 $('ej').onchange=e=>{if(e.target.value){$('e').value=e.target.value;go()}};
 $('ltx').oninput=()=>render($('prev'),$('ltx').value); 
 document.querySelectorAll('[data-t]').forEach(b=>b.onclick=()=>{$('ltx').value=b.dataset.t;render($('prev'),b.dataset.t)});
 addEventListener('load',()=>{render($('prev'),$('ltx').value);setTimeout(go,300)});
</script>
"""; title = "Fórmulas · Julia + spkui", width = 900, height = 860)
println("cerrada, código ", code)
