/* demo_ui.c — widgets de spkui desde C, sin HTML.
 * Windows (MinGW), desde esta carpeta:  compila.cmd (sin consola)  o  depura.cmd (con consola, muestra los avisos [spkui-ui])
 * Necesita al lado del exe solo spkui.dll (spork.min.js/css y ui.js van dentro; requiere la DLL recompilada con cargo). spkui_dll.h y spkui_ui.h estan aqui.
 */
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include "spkui_ui.h"

#define N 256

static int n = 0;
static int promediar = 0, prom_ok = 0;   /* «Promediar»: media móvil exponencial de las últimas pasadas */
static double prom[N];

/* Espectro sintético: un pico en la frecuencia elegida más ruido. */
static void espectro(double freq_mhz, double ganancia) {
    double d[N]; int i;
    for (i = 0; i < N; i++) {
        double f = 430.0 + 10.0 * i / (N - 1);                 /* ventana de 430 a 440 MHz */
        double pico = exp(-pow((f - freq_mhz) / 0.15, 2.0));
        d[i] = -90.0 + ganancia * 0.5 * pico + (rand() % 100) / 25.0;
    }
    if (promediar) {                                            /* el ruido baja y el pico se estabiliza */
        for (i = 0; i < N; i++) prom[i] = prom_ok ? 0.8 * prom[i] + 0.2 * d[i] : d[i];
        prom_ok = 1;
        memcpy(d, prom, sizeof d);
    } else prom_ok = 0;
    ui_plot_data("espectro", d, N);
}

static void on_event(const char *id, const char *data, void *user) {
    static double freq = 433.9, gain = 40.0;
    static int barriendo = 0, paso = 0;      /* el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva */
    char modo[16];
    (void)user;

    if      (!strcmp(id, "ui:ready")) espectro(freq, gain);          /* primer espectro al abrir la ventana */
    else if (!strcmp(id, "freq")) { freq = ui_num(data); espectro(freq, gain); }
    else if (!strcmp(id, "gain")) { gain = ui_num(data); espectro(freq, gain); }
    else if (!strcmp(id, "barrido")) {                              /* pulsa: empieza a barrer 430→440; otra vez: para */
        barriendo = !barriendo;
        if (barriendo) { paso = 0; freq = 430.0; ui_every("tick", 40); } else ui_cancel("tick");
        ui_set_str("estado", barriendo ? "barriendo…" : "barrido parado");
    }
    else if (!strcmp(id, "tick")) {                                 /* temporizador de la página (ui_every) */
        paso++;
        freq = floor((430.0 + paso * 0.1) * 10.0 + 0.5) / 10.0;
        if (paso >= 100) { freq = 440.0; barriendo = 0; ui_cancel("tick"); ui_set_str("estado", "barrido terminado"); }
        ui_set_num("freq", freq); espectro(freq, gain);
    }
    else if (!strcmp(id, "modo") && ui_str(data, modo, sizeof modo)) {
        ui_set_str("estado", modo);
    }
    else if (!strcmp(id, "mas"))   ui_set_num("n", ++n);
    else if (!strcmp(id, "menos")) ui_set_num("n", --n);
    else if (!strcmp(id, "reset")) { n = 0; barriendo = 0; prom_ok = 0; ui_cancel("tick"); ui_set_num("n", 0); ui_set_num("freq", 433.9); freq = 433.9; espectro(freq, gain); }
    else if (!strcmp(id, "avg")) {
        promediar = ui_bool(data); prom_ok = 0;
        ui_set_str("estado", promediar ? "promediado ON" : "promediado OFF");
    }
}

int main(void) {
    ui_window("Frecuencias (spkui ui)", 520, 780);
    ui_theme("light", "#7c3aed");

    ui_h1("Receptor");
    UI_CARD {
        ui_bind_dec("freq", "Frecuencia: {} MHz", 1);
        ui_slider_ex("freq", 430, 440, 0.1, 433.9, 1);
        ui_bind_dec("gain", "Ganancia: {} dB", 0);
        ui_slider_ex("gain", 0, 100, 1, 40, 1);
        ui_progress("gain", 0, 100);
    }

    UI_ROW {
        ui_select("modo", "fm=FM|am=AM|usb=USB", "fm");
        ui_tag("input", "id=avg type=checkbox", "Promediar");   /* forma genérica con nombres HTML */
    }
    ui_bind("estado", "Estado: {}");

    ui_plot("espectro", 200, -100, -30, 256);   /* eje Y de -100 a -30 dB: cabe el pico a ganancia 100 */
    UI_ROW { ui_button("barrido", "Barrido"); ui_button_v("reset", "Reset", "outlined"); }

    ui_hr();
    ui_h3("Contador");
    UI_ROW { ui_button("menos", "-1"); ui_bind("n", "{}"); ui_button("mas", "+1"); }

    ui_state_num("n", 0);
    ui_state_str("estado", "listo");
    ui_on(on_event, NULL);
    return ui_run(".");
}
