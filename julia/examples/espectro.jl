# Analizador de espectro: Julia calcula (FFT radix-2 propia, promedio de varias señales, picos con interpolación parabólica)
# y la página dibuja (ejes, rejilla, picos marcados). Sin paquetes externos.
# Desde la carpeta julia/:   julia --project=. examples/espectro.jl
# Carga Spkui desde ../src: funciona con doble clic / «Abrir con julia.exe» (sin --project=.)
include(joinpath(@__DIR__, "..", "src", "Spkui.jl"))
using .Spkui

const FS = 1024.0
const PROMEDIOS = 8                       # espectros promediados: alisa el suelo de ruido y deja los picos claros

# FFT radix-2 iterativa, in situ (length(x) potencia de 2)
const _tw = Dict{Int,Vector{ComplexF64}}()
twiddles(n) = get!(_tw, n) do
    [cis(-2π * k / n) for k in 0:n÷2-1]
end

function fft!(x::Vector{ComplexF64})
    n = length(x)
    j = 0
    for i in 1:n-1                       # reordenación por inversión de bits
        bit = n >> 1
        while j & bit != 0
            j ⊻= bit; bit >>= 1
        end
        j ⊻= bit
        i < j && ((x[i+1], x[j+1]) = (x[j+1], x[i+1]))
    end
    w = twiddles(n)
    len = 2
    while len <= n
        paso = n ÷ len
        for i in 0:len:n-1, k in 0:len÷2-1
            a = i + k + 1; b = a + len ÷ 2
            t = w[k*paso+1] * x[b]
            x[b] = x[a] - t
            x[a] += t
        end
        len <<= 1
    end
    x
end

function calcular(f1, f2, ruido, n, hann)
    t = (0:n-1) ./ FS
    base = sin.(2π * f1 .* t) .+ 0.5 .* sin.(2π * f2 .* t)
    w = hann ? 0.5 .* (1 .- cos.(2π .* (0:n-1) ./ (n - 1))) : ones(n)
    suma = zeros(n ÷ 2)
    primera = base
    ms = 0.0
    for r in 1:PROMEDIOS
        s = base .+ ruido .* (2 .* rand(n) .- 1)
        r == 1 && (primera = s)
        ms += @elapsed X = fft!(ComplexF64.(s .* w))
        suma .+= abs2.(X[1:n÷2])
    end
    mag = 10 .* log10.((suma ./ PROMEDIOS) .* 4 ./ sum(w)^2 .+ 1e-18)     # 10·log10(potencia media) = 20·log10(amplitud)
    primera, mag, ms / PROMEDIOS * 1000
end

# dos picos más altos (máximos locales > -70 dB, separados), con interpolación parabólica
function picos(mag, n)
    res = [(0.0, -200.0), (0.0, -200.0)]
    for found in 1:2
        best = 0
        for k in 3:length(mag)-1
            (mag[k] < -70 || mag[k] < mag[k-1] || mag[k] < mag[k+1]) && continue
            found == 2 && abs((k - 1) * FS / n - res[1][1]) < 8 * FS / n && continue
            (best == 0 || mag[k] > mag[best]) && (best = k)
        end
        best == 0 && break
        a, b, c = mag[best-1], mag[best], mag[best+1]
        den = a - 2b + c
        d = den != 0 ? 0.5 * (a - c) / den : 0.0
        res[found] = ((best - 1 + d) * FS / n, b - 0.25 * (a - c) * d)
    end
    res
end

num(data, k, d) = (m = match(Regex("\"$k\":\\s*(-?[0-9.]+)"), data); m === nothing ? d : parse(Float64, m.captures[1]))

on_message() do name, data
    name == "params" || return
    p_(k, d) = num(data, k, d)            # parámetro numérico del JSON que manda la página
    n = clamp(Int(p_("n", 2048)), 64, 16384)
    n = 2^ceil(Int, log2(n))
    señal, mag, ms = calcular(p_("f1", 50), p_("f2", 120), p_("noise", 0.2), n, p_("hann", 1) != 0)
    p = picos(mag, n)
    bins = length(mag); m = min(bins, 1024)
    esp = [maximum(@view mag[(j*bins÷m)+1:max((j*bins÷m)+1, ((j+1)*bins÷m))]) for j in 0:m-1]   # máximo por tramo
    f(x; d = 2) = round(x; digits = d)
    eval_js("draw([$(join(f.(señal[1:min(n, 400)]; d = 3), ','))],[$(join(f.(esp; d = 1), ','))]," *
            "{n:$n,fs:$(Int(FS)),ms:$(f(ms; d = 4)),k:$PROMEDIOS,p1:[$(f(p[1][1]; d = 2)),$(f(p[1][2]; d = 1))],p2:[$(f(p[2][1]; d = 2)),$(f(p[2][2]; d = 1))]})")
end

const HTML = raw"""
<!doctype html><meta charset=utf-8><title>Espectro</title>
<style>
body{margin:0;background:#10141c;color:#d8dee9;font:14px system-ui,sans-serif}
h1{font-size:16px;margin:14px 18px 2px;color:#8fbcff}
.sub{margin:0 18px 10px;color:#7d8aa3;font-size:12px}
.ctl{display:grid;grid-template-columns:repeat(5,1fr);gap:10px 18px;margin:0 18px 10px}
.ctl label{display:block;font-size:12px;color:#9aa7bf}.ctl b{color:#fff;font-weight:600}
input[type=range]{width:100%}select{width:100%;background:#1b2230;color:#fff;border:1px solid #2c3750;padding:3px}
canvas{display:block;margin:6px 18px;background:#0b0f16;border:1px solid #232c3f;border-radius:6px}
#info{margin:8px 18px;padding:8px 12px;background:#17202e;border-left:3px solid #4c9aff;border-radius:4px;font-size:13px}
</style>
<h1>Analizador de espectro · Julia</h1>
<p class=sub>Señal y FFT calculadas en Julia · interfaz HTML/Canvas en spkui</p>
<div class=ctl>
<div><label>Frecuencia 1: <b id=l1></b> Hz</label><input id=f1 type=range min=5 max=480 step=1 value=50></div>
<div><label>Frecuencia 2: <b id=l2></b> Hz</label><input id=f2 type=range min=5 max=480 step=1 value=120></div>
<div><label>Ruido: <b id=l3></b></label><input id=noise type=range min=0 max=2 step=0.05 value=0.2></div>
<div><label>Puntos FFT</label><select id=n><option>256<option>1024<option selected>2048<option>4096<option>16384</select></div>
<div><label><input id=hann type=checkbox checked> Ventana Hann</label><br>
<label><input id=anim type=checkbox> Barrer frecuencia 2</label></div>
</div>
<canvas id=c1 width=900 height=170></canvas>
<canvas id=c2 width=900 height=250></canvas>
<div id=info>...</div>
<script>
var $=function(i){return document.getElementById(i)};
function send(){
  $('l1').textContent=$('f1').value;$('l2').textContent=$('f2').value;$('l3').textContent=(+$('noise').value).toFixed(2);
  spkui_emit('params',{f1:+$('f1').value,f2:+$('f2').value,noise:+$('noise').value,n:+$('n').value,hann:$('hann').checked?1:0});
}
function grid(g,w,h,xs,ys,fx,fy){
  g.fillStyle='#0b0f16';g.fillRect(0,0,w,h);g.strokeStyle='#1d2638';g.fillStyle='#5c6b87';g.font='11px sans-serif';g.lineWidth=1;
  for(var i=0;i<=xs;i++){var x=40+(w-50)*i/xs;g.beginPath();g.moveTo(x,6);g.lineTo(x,h-18);g.stroke();g.fillText(fx(i/xs),x-10,h-5);}
  for(var j=0;j<=ys;j++){var y=6+(h-24)*j/ys;g.beginPath();g.moveTo(40,y);g.lineTo(w-10,y);g.stroke();g.fillText(fy(j/ys),2,y+4);}
}
function draw(t,s,o){
  var a=$('c1'),g=a.getContext('2d'),w=a.width,h=a.height;
  grid(g,w,h,8,4,function(u){return (u*t.length/o.fs*1000).toFixed(0)+'ms'},function(u){return (2.5-5*u).toFixed(1)});
  g.strokeStyle='#ffd166';g.lineWidth=1.4;g.beginPath();
  for(var i=0;i<t.length;i++){var x=40+(w-50)*i/(t.length-1),y=6+(h-24)*(0.5-t[i]/5);i?g.lineTo(x,y):g.moveTo(x,y);}g.stroke();
  var b=$('c2'),k=b.getContext('2d');w=b.width;h=b.height;
  grid(k,w,h,8,5,function(u){return (u*o.fs/2).toFixed(0)+'Hz'},function(u){return (6-106*u).toFixed(0)+'dB'});
  var gr=k.createLinearGradient(0,0,0,h);gr.addColorStop(0,'rgba(76,154,255,.55)');gr.addColorStop(1,'rgba(76,154,255,.03)');
  k.beginPath();k.moveTo(40,h-18);
  for(var i=0;i<s.length;i++){var x=40+(w-50)*i/(s.length-1),v=Math.max(-100,s[i]),y=6+(h-24)*(6-v)/106;k.lineTo(x,y);}
  k.lineTo(w-10,h-18);k.closePath();k.fillStyle=gr;k.fill();
  k.strokeStyle='#4c9aff';k.lineWidth=1.2;k.beginPath();
  for(var i=0;i<s.length;i++){var x=40+(w-50)*i/(s.length-1),v=Math.max(-100,s[i]),y=6+(h-24)*(6-v)/106;i?k.lineTo(x,y):k.moveTo(x,y);}k.stroke();
  [o.p1,o.p2].forEach(function(p){if(p[1]<-150)return;var x=40+(w-50)*p[0]/(o.fs/2),y=6+(h-24)*(6-p[1])/106;
    k.fillStyle='#ff6b6b';k.beginPath();k.arc(x,y,3.5,0,7);k.fill();k.fillText(p[0].toFixed(1)+' Hz',x+6,y-4);});
  var tm=o.ms<1?(o.ms*1000).toFixed(0)+' µs':o.ms.toFixed(2)+' ms';
  $('info').innerHTML='FFT de <b>'+o.n+'</b> puntos en <b>'+tm+'</b> (Julia, media de '+o.k+') · resolución '+(o.fs/o.n).toFixed(2)+' Hz · picos: <b>'+o.p1[0].toFixed(1)+' Hz</b> ('+o.p1[1].toFixed(1)+' dB), <b>'+o.p2[0].toFixed(1)+' Hz</b> ('+o.p2[1].toFixed(1)+' dB)';
}
['f1','f2','noise','n','hann'].forEach(function(i){$(i).addEventListener('input',send);$(i).addEventListener('change',send);});
var ph=0;setInterval(function(){if(!$('anim').checked)return;ph+=0.04;$('f2').value=Math.round(250+220*Math.sin(ph));send();},60);
setTimeout(send,150);
</script>
"""

run_html(HTML; title = "Espectro · Julia + spkui", width = 960, height = 720)
