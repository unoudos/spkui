#include <stdio.h>
#include <string.h>
#include "spkui_dll.h"

static int n = 0;

static void on_msg(const char *name, const char *data, void *user) {
    char js[96];
    (void)data; (void)user;
    n = strcmp(name, "mas") == 0 ? n + 1 : 0;
    snprintf(js, sizeof js, "document.getElementById('n').textContent = %d", n);
    spkui_eval(js);
}

static const char *HTML =
    "<!doctype html><meta charset=utf-8>"
    "<body style=\"font:24px sans-serif;text-align:center;margin-top:60px\">"
    "<h1 id=n>0</h1>"
    "<button onclick=\"spkui_emit('mas',{})\">+1</button> "
    "<button onclick=\"spkui_emit('reset',{})\">Reset</button></body>";

int main(void) {
    printf("%s\n", spkui_version());
    spkui_set_message_callback(on_msg, NULL);
    int r = spkui_run_html(HTML, "Contador (spkui como DLL)", 360, 260, ".", 0);
    printf("cerrada, codigo %d\n", r);
    return r;
}
