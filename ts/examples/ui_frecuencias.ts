// Receptor de frecuencias (equivalente a demo_ui.c y ui_frecuencias.py).
import * as ui from "../src/ui.ts";

const N = 256;
let freq = 433.9, gain = 40, barriendo = false;
let promediar = false, paso = 0;      // el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva de flotantes
let prom: number[] | null = null;      // media móvil exponencial de las últimas pasadas

/** Un pico en la frecuencia elegida (su altura depende de la ganancia) más ruido; ventana 430–440 MHz. */
function espectro() {
  const d = Array.from({ length: N }, (_, i) => {
    const f = 430 + (10 * i) / (N - 1);
    const pico = Math.exp(-(((f - freq) / 0.15) ** 2));
    return -90 + gain * 0.5 * pico + Math.random() * 4;
  });
  let out = d;
  if (promediar) {   // con «Promediar» el ruido baja y el pico se estabiliza
    prom = prom ? prom.map((a, i) => 0.8 * a + 0.2 * d[i]) : d;
    out = prom;
  } else prom = null;
  ui.plotData("espectro", out);
}

ui.window("Receptor", 520, 680);
ui.card(() => {
  ui.h3("Sintonía");
  ui.bind("freq", "Frecuencia: {} MHz", 1);
  ui.slider("freq", 430, 440, freq, { step: 0.1 });
  ui.bind("gain", "Ganancia: {} dB", 0);
  ui.slider("gain", 0, 100, gain, { step: 1 });
  ui.progress("gain", 0, 100);
});
ui.row(() => {
  ui.select("modo", { fm: "FM", am: "AM", usb: "USB" });
  ui.checkbox("avg", "Promediar");
});
ui.row(() => ui.bind("estado", "Estado: {}"));
ui.state("estado", "listo");
ui.plot("espectro", 200, -100, -30, N);
ui.row(() => {
  ui.button("barrido", "Barrido");
  ui.button("reset", "Reset", { variant: "outlined" });
});

ui.on("ui:ready", espectro);
ui.on("freq", (v: number) => { freq = v; espectro(); });
ui.on("gain", (v: number) => { gain = v; espectro(); });
// pulsa Barrido: empieza a barrer 430→440; otra vez: para. ui.every = temporizador en la página (llega "tick" cada 40 ms)
ui.on("barrido", () => {
  barriendo = !barriendo;
  if (barriendo) { paso = 0; freq = 430; ui.every("tick", 40); } else ui.cancel("tick");
  ui.set("estado", barriendo ? "barriendo…" : "barrido parado");
});
ui.on("tick", () => {
  paso++;
  freq = Math.round((430 + paso * 0.1) * 10) / 10;
  if (paso >= 100) { freq = 440; barriendo = false; ui.cancel("tick"); ui.set("estado", "barrido terminado"); }
  ui.set("freq", freq);
  espectro();
});
ui.on("reset", () => { barriendo = false; prom = null; ui.cancel("tick"); freq = 433.9; ui.set("freq", freq); espectro(); });
ui.on("modo", (v: string) => ui.set("estado", `modo ${v}`));
ui.on("avg", (v: boolean) => { promediar = v; prom = null; ui.set("estado", v ? "promediado ON" : "promediado OFF"); });

ui.run();
