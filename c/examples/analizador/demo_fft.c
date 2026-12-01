/*
 * demo_fft.c — analizador de espectro: el cálculo es C puro, la interfaz es HTML/Canvas dentro de spkui.dll.
 *
 * La página manda los parámetros (frecuencias, ruido, nº de puntos, ventana) con spkui_emit('params', {...}).
 * Aquí se genera la señal, se hace una FFT radix-2 de verdad (hasta 16384 puntos), se miden picos con
 * interpolación parabólica y se cronometra la FFT; el resultado vuelve con spkui_eval('draw(...)').
 *
 * Compilar (ver compila.txt):
 *   Windows/MinGW:  gcc demo_fft.c -I. ../target/release/spkui.dll -o demo_fft.exe
 *   Linux:          gcc demo_fft.c -I. -L../target/release -lspkui -lm -Wl,-rpath,../target/release -o demo_fft
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <time.h>
#include "spkui_dll.h"

#define PI 3.14159265358979323846
#define FS 1024.0            /* frecuencia de muestreo (Hz) */
#define NMAX 16384
#define TPLOT 400            /* muestras del dominio del tiempo que se dibujan */
#define SPMAX 1024           /* puntos máximos del espectro que se envían (máximo por tramo) */

static double re[NMAX], im[NMAX], win[NMAX], sig[NMAX], mag[NMAX / 2];
static unsigned rng = 12345u;

static double frand(void) {          /* ruido uniforme [-1, 1), determinista */
    rng = rng * 1664525u + 1013904223u;
    return ((rng >> 8) & 0xFFFF) / 32768.0 - 1.0;
}

/* FFT iterativa radix-2 in situ (n potencia de 2) */
static void fft(double *xr, double *xi, int n) {
    for (int i = 1, j = 0; i < n; i++) {
        int bit = n >> 1;
        for (; j & bit; bit >>= 1) j ^= bit;
        j ^= bit;
        if (i < j) { double t = xr[i]; xr[i] = xr[j]; xr[j] = t; t = xi[i]; xi[i] = xi[j]; xi[j] = t; }
    }
    for (int len = 2; len <= n; len <<= 1) {
        double ang = -2.0 * PI / len, wlr = cos(ang), wli = sin(ang);
        for (int i = 0; i < n; i += len) {
            double wr = 1.0, wi = 0.0;
            for (int k = 0; k < len / 2; k++) {
                int a = i + k, b = i + k + len / 2;
                double ur = xr[a], ui = xi[a];
                double vr = xr[b] * wr - xi[b] * wi, vi = xr[b] * wi + xi[b] * wr;
                xr[a] = ur + vr; xi[a] = ui + vi;
                xr[b] = ur - vr; xi[b] = ui - vi;
                double nwr = wr * wlr - wi * wli;
                wi = wr * wli + wi * wlr; wr = nwr;
            }
        }
    }
}

/* lee un número de un JSON plano {"clave":123.4,...}; def si no está */
static double num(const char *json, const char *key, double def) {
    char pat[32];
    snprintf(pat, sizeof pat, "\"%s\":", key);
    const char *p = strstr(json, pat);
    return p ? strtod(p + strlen(pat), NULL) : def;
}

static void on_msg(const char *name, const char *data, void *user) {
    (void)user;
    if (strcmp(name, "params") != 0) return;

    double f1 = num(data, "f1", 50), f2 = num(data, "f2", 120), noise = num(data, "noise", 0.2);
    int n = (int)num(data, "n", 2048), hann = (int)num(data, "hann", 1);
    if (n < 64) n = 64;
    if (n > NMAX) n = NMAX;
    { int p = 64; while (p < n) p <<= 1; n = p; }      /* potencia de 2 */

    /* señal: dos senos (amplitud 1 y 0.5) + ruido */
    double wsum = 0.0;
    for (int i = 0; i < n; i++) {
        double t = i / FS;
        sig[i] = sin(2 * PI * f1 * t) + 0.5 * sin(2 * PI * f2 * t) + noise * frand();
        win[i] = hann ? 0.5 * (1.0 - cos(2 * PI * i / (n - 1))) : 1.0;
        wsum += win[i];
    }

    /* cronometrar la FFT: 100 repeticiones */
    const int reps = 100;
    clock_t c0 = clock();
    for (int r = 0; r < reps; r++) {
        for (int i = 0; i < n; i++) { re[i] = sig[i] * win[i]; im[i] = 0.0; }
        fft(re, im, n);
    }
    double ms = (double)(clock() - c0) * 1000.0 / CLOCKS_PER_SEC / reps;

    /* magnitud en dB (un seno de amplitud A sale en 20·log10(A)) */
    int bins = n / 2;
    for (int k = 0; k < bins; k++) mag[k] = 20.0 * log10(2.0 * sqrt(re[k] * re[k] + im[k] * im[k]) / wsum + 1e-9);

    /* dos picos más altos (máximos locales > -70 dB, separados), con interpolación parabólica */
    double pf[2] = {0, 0}, pd[2] = {-200, -200};
    for (int found = 0; found < 2; found++) {
        int best = -1;
        for (int k = 2; k < bins - 1; k++) {
            if (mag[k] < -70 || mag[k] < mag[k - 1] || mag[k] < mag[k + 1]) continue;
            if (found == 1 && fabs(k * FS / n - pf[0]) < 8.0 * FS / n) continue;
            if (best < 0 || mag[k] > mag[best]) best = k;
        }
        if (best < 0) break;
        double a = mag[best - 1], b = mag[best], c = mag[best + 1];
        double den = a - 2 * b + c, d = den != 0 ? 0.5 * (a - c) / den : 0;
        pf[found] = (best + d) * FS / n;
        pd[found] = b - 0.25 * (a - c) * d;
    }

    /* respuesta: draw([tiempo], [espectro], {info}) */
    const int CAP = 96 * 1024;
    char *buf = (char *)malloc(CAP);
    if (!buf) return;
    int o = snprintf(buf, CAP, "draw([");
    int nt = n < TPLOT ? n : TPLOT;
    for (int i = 0; i < nt; i++) o += snprintf(buf + o, CAP - o, "%s%.3f", i ? "," : "", sig[i]);
    o += snprintf(buf + o, CAP - o, "],[");
    int m = bins < SPMAX ? bins : SPMAX;
    for (int j = 0; j < m; j++) {                     /* máximo por tramo: no se pierden picos al decimar */
        int a = (int)((long long)j * bins / m), b = (int)((long long)(j + 1) * bins / m);
        if (b <= a) b = a + 1;
        double mx = -200;
        for (int k = a; k < b; k++) if (mag[k] > mx) mx = mag[k];
        o += snprintf(buf + o, CAP - o, "%s%.1f", j ? "," : "", mx);
    }
    snprintf(buf + o, CAP - o, "],{n:%d,fs:%.0f,ms:%.4f,p1:[%.2f,%.1f],p2:[%.2f,%.1f]})",
             n, FS, ms, pf[0], pd[0], pf[1], pd[1]);
    spkui_eval(buf);                                    /* spkui_eval copia la cadena: se puede liberar ya */
    free(buf);
}

static const char *HTML =
    "<!doctype html><meta charset=utf-8><title>FFT</title>"
    "<style>"
    "body{margin:0;background:#10141c;color:#d8dee9;font:14px system-ui,sans-serif}"
    "h1{font-size:16px;margin:14px 18px 2px;color:#8fbcff}"
    ".sub{margin:0 18px 10px;color:#7d8aa3;font-size:12px}"
    ".ctl{display:grid;grid-template-columns:repeat(5,1fr);gap:10px 18px;margin:0 18px 10px}"
    ".ctl label{display:block;font-size:12px;color:#9aa7bf}.ctl b{color:#fff;font-weight:600}"
    "input[type=range]{width:100%}select{width:100%;background:#1b2230;color:#fff;border:1px solid #2c3750;padding:3px}"
    "canvas{display:block;margin:6px 18px;background:#0b0f16;border:1px solid #232c3f;border-radius:6px}"
    "#info{margin:8px 18px;padding:8px 12px;background:#17202e;border-left:3px solid #4c9aff;border-radius:4px;font-size:13px}"
    "</style>"
    "<h1>Analizador de espectro</h1>"
    "<p class=sub>Señal y FFT calculadas en C · interfaz HTML/Canvas en spkui.dll</p>"
    "<div class=ctl>"
    "<div><label>Frecuencia 1: <b id=l1></b> Hz</label><input id=f1 type=range min=5 max=480 step=1 value=50></div>"
    "<div><label>Frecuencia 2: <b id=l2></b> Hz</label><input id=f2 type=range min=5 max=480 step=1 value=120></div>"
    "<div><label>Ruido: <b id=l3></b></label><input id=noise type=range min=0 max=2 step=0.05 value=0.2></div>"
    "<div><label>Puntos FFT</label><select id=n><option>256<option>1024<option selected>2048<option>4096<option>16384</select></div>"
    "<div><label><input id=hann type=checkbox checked> Ventana Hann</label><br>"
    "<label><input id=anim type=checkbox> Barrer frecuencia 2</label></div>"
    "</div>"
    "<canvas id=c1 width=900 height=170></canvas>"
    "<canvas id=c2 width=900 height=250></canvas>"
    "<div id=info>...</div>"
    "<script>"
    "var $=function(i){return document.getElementById(i)};"
    "function send(){"
    "  $('l1').textContent=$('f1').value;$('l2').textContent=$('f2').value;$('l3').textContent=(+$('noise').value).toFixed(2);"
    "  spkui_emit('params',{f1:+$('f1').value,f2:+$('f2').value,noise:+$('noise').value,n:+$('n').value,hann:$('hann').checked?1:0});"
    "}"
    "function grid(g,w,h,xs,ys,fx,fy){"
    "  g.fillStyle='#0b0f16';g.fillRect(0,0,w,h);g.strokeStyle='#1d2638';g.fillStyle='#5c6b87';g.font='11px sans-serif';g.lineWidth=1;"
    "  for(var i=0;i<=xs;i++){var x=40+(w-50)*i/xs;g.beginPath();g.moveTo(x,6);g.lineTo(x,h-18);g.stroke();g.fillText(fx(i/xs),x-10,h-5);}"
    "  for(var j=0;j<=ys;j++){var y=6+(h-24)*j/ys;g.beginPath();g.moveTo(40,y);g.lineTo(w-10,y);g.stroke();g.fillText(fy(j/ys),2,y+4);}"
    "}"
    "function draw(t,s,o){"
    "  var a=$('c1'),g=a.getContext('2d'),w=a.width,h=a.height;"
    "  grid(g,w,h,8,4,function(u){return (u*t.length/o.fs*1000).toFixed(0)+'ms'},function(u){return (2.5-5*u).toFixed(1)});"
    "  g.strokeStyle='#ffd166';g.lineWidth=1.4;g.beginPath();"
    "  for(var i=0;i<t.length;i++){var x=40+(w-50)*i/(t.length-1),y=6+(h-24)*(0.5-t[i]/5);i?g.lineTo(x,y):g.moveTo(x,y);}g.stroke();"
    "  var b=$('c2'),k=b.getContext('2d');w=b.width;h=b.height;"
    "  grid(k,w,h,8,5,function(u){return (u*o.fs/2).toFixed(0)+'Hz'},function(u){return (6-106*u).toFixed(0)+'dB'});"
    "  var gr=k.createLinearGradient(0,0,0,h);gr.addColorStop(0,'rgba(76,154,255,.55)');gr.addColorStop(1,'rgba(76,154,255,.03)');"
    "  k.beginPath();k.moveTo(40,h-18);"
    "  for(var i=0;i<s.length;i++){var x=40+(w-50)*i/(s.length-1),v=Math.max(-100,s[i]),y=6+(h-24)*(6-v)/106;k.lineTo(x,y);}"
    "  k.lineTo(w-10,h-18);k.closePath();k.fillStyle=gr;k.fill();"
    "  k.strokeStyle='#4c9aff';k.lineWidth=1.2;k.beginPath();"
    "  for(var i=0;i<s.length;i++){var x=40+(w-50)*i/(s.length-1),v=Math.max(-100,s[i]),y=6+(h-24)*(6-v)/106;i?k.lineTo(x,y):k.moveTo(x,y);}k.stroke();"
    "  [o.p1,o.p2].forEach(function(p){if(p[1]<-150)return;var x=40+(w-50)*p[0]/(o.fs/2),y=6+(h-24)*(6-p[1])/106;"
    "    k.fillStyle='#ff6b6b';k.beginPath();k.arc(x,y,3.5,0,7);k.fill();k.fillText(p[0].toFixed(1)+' Hz',x+6,y-4);});"
    "  var tm=o.ms<1?(o.ms*1000).toFixed(0)+' \\u00b5s':o.ms.toFixed(2)+' ms';"
    "  $('info').innerHTML='FFT de <b>'+o.n+'</b> puntos en <b>'+tm+'</b> (C, media de 100) \\u00b7 resoluci\\u00f3n '+(o.fs/o.n).toFixed(2)+' Hz \\u00b7 picos: <b>'+o.p1[0].toFixed(1)+' Hz</b> ('+o.p1[1].toFixed(1)+' dB), <b>'+o.p2[0].toFixed(1)+' Hz</b> ('+o.p2[1].toFixed(1)+' dB)';"
    "}"
    "['f1','f2','noise','n','hann'].forEach(function(i){$(i).addEventListener('input',send);$(i).addEventListener('change',send);});"
    "var ph=0;setInterval(function(){if(!$('anim').checked)return;ph+=0.04;$('f2').value=Math.round(250+220*Math.sin(ph));send();},60);"
    "setTimeout(send,150);"
    "</script>";

int main(void) {
    printf("%s\n", spkui_version());
    spkui_set_message_callback(on_msg, NULL);
    int r = spkui_run_html(HTML, "FFT en C \xC2\xB7 spkui como DLL", 960, 720, ".", 0);
    printf("cerrada, codigo %d\n", r);
    return r;
}
