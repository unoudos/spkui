/* ui_contador.c — contador con widgets, sin escribir HTML. Se compila como demo_ui.c (ver compila.cmd / compila.sh). */
#include "spkui_ui.h"

static int n = 0;

static void on_event(const char *id, const char *data, void *user) {
    (void)data; (void)user;
    if      (!strcmp(id, "mas"))   ui_set_num("n", ++n);
    else if (!strcmp(id, "reset")) ui_set_num("n", n = 0);
}

int main(void) {
    ui_window("Contador (C)", 360, 260);
    ui_h1("Contador");
    ui_bind("n", "Valor: {}");
    UI_ROW {
        ui_button("mas", "+1");
        ui_button_v("reset", "Reset", "outlined");
    }
    ui_state_num("n", 0);
    ui_on(on_event, NULL);
    return ui_run(".");
}
