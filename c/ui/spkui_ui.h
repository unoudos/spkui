/*
 * spkui_ui.h — widgets para spkui.dll desde C, sin escribir HTML. Cabecera única (include y listo).
 *
 *   #include "spkui_ui.h"
 *   ui_window("Mi app", 420, 360);
 *     ui_h1("Contador");
 *     ui_bind("n", "Valor: {}");           // etiqueta que lee el estado "n"
 *     ui_row(); ui_button("mas", "+1"); ui_button("reset", "Reset"); ui_end();
 *   ui_state_num("n", 0);
 *   ui_on(mi_callback, NULL);               // void mi_callback(const char *id, const char *data, void *user)
 *   return ui_run(".");                     // carpeta base de la página (ui.js va dentro de la DLL); bloquea hasta cerrar
 *
 * Los nombres son los de HTML (input type=range, select, progress…): vocabulario completo en UI.md.
 * Forma genérica:  ui_tag("input", "id=freq type=range min=430 max=440", NULL);  ui_tag("button", "id=mas", "+1");
 * Un atributo mal escrito se avisa por stderr al abrir la ventana ("atributo desconocido "stpe"… ¿quisiste decir "step"?").
 *
 * Contenedores con llaves:  UI_ROW { ui_button("a", "A"); ui_button("b", "B"); }   (también UI_COL, UI_CARD, UI_DIV, UI_BOX)
 *
 * Reglas:
 *   · cada widget lleva un id ÚNICO; ese id es el nombre del evento que llega a tu callback.
 *   · slider / input / checkbox / select crean un estado con su mismo id; ui_bind / ui_progress lo leen.
 *   · los bind se resuelven en la página (sin viaje a tu código): arrastrar un slider actualiza la etiqueta al instante.
 *   · evento "ui:ready": la ventana ya está lista (cárgale aquí los datos iniciales; antes de ui_run no existe).
 *   · datos del evento: {"v": valor}  → ui_num(data), ui_str(data, buf, n), ui_bool(data).
 *   · tras ui_run puedes cambiar la ventana desde cualquier hilo: ui_set_num, ui_set_str, ui_plot_push…
 */
#ifndef SPKUI_UI_H
#define SPKUI_UI_H

#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "spkui_dll.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*ui_cb)(const char *id, const char *data, void *user);   /* = spkui_msg_cb */

#define UI__MAXDEPTH 32

typedef struct {
    char  *tree; size_t tlen, tcap;        /* hijos del árbol (JSON) */
    char  *state; size_t slen, scap;       /* estados iniciales (JSON) */
    int    depth; int nc[UI__MAXDEPTH];    /* contenedores abiertos / ¿ya hay hijo? */
    int    sc;                             /* ¿ya hay estado? */
    char   title[128]; unsigned w, h, flags;
    char   theme[16], primary[32];
    ui_cb  cb; void *user;
} ui__ctx;

static ui__ctx ui__g;

/* ── buffers ─────────────────────────────────────────────────────────────────────────────────────── */
static void ui__put(char **buf, size_t *len, size_t *cap, const char *s, size_t n) {
    if (*len + n + 1 > *cap) {
        size_t nc = *cap ? *cap : 256;
        while (*len + n + 1 > nc) nc *= 2;
        char *p = (char *)realloc(*buf, nc);
        if (!p) return;
        *buf = p; *cap = nc;
    }
    memcpy(*buf + *len, s, n); *len += n; (*buf)[*len] = 0;
}
static void ui__t(const char *s) { ui__put(&ui__g.tree, &ui__g.tlen, &ui__g.tcap, s, strlen(s)); }
static void ui__s(const char *s) { ui__put(&ui__g.state, &ui__g.slen, &ui__g.scap, s, strlen(s)); }

/* Cadena JSON entre comillas. Escapa " \ controles y '<' (para poder ir dentro de <script>). */
static void ui__jstr(void (*out)(const char *), const char *s) {
    char tmp[8];
    out("\"");
    for (; s && *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (c == '"') out("\\\"");
        else if (c == '\\') out("\\\\");
        else if (c == '\n') out("\\n");
        else if (c == '\r') out("\\r");
        else if (c == '\t') out("\\t");
        else if (c < 0x20 || c == '<' || c == '>' || c == '&') { snprintf(tmp, sizeof tmp, "\\u%04x", c); out(tmp); }
        else { tmp[0] = (char)c; tmp[1] = 0; out(tmp); }
    }
    out("\"");
}
static void ui__num(void (*out)(const char *), double v) {
    char tmp[40];
    if (v != v || v > 1e300 || v < -1e300) v = 0;
    snprintf(tmp, sizeof tmp, "%.12g", v);
    out(tmp);
}

/* ── construcción del árbol ──────────────────────────────────────────────────────────────────────── */
static void ui__begin(const char *type) {
    if (ui__g.nc[ui__g.depth]) ui__t(",");
    ui__g.nc[ui__g.depth] = 1;
    ui__t("{\"t\":"); ui__jstr(ui__t, type);
}
static void ui__ks(const char *k, const char *v) { if (!v) return; ui__t(",\""); ui__t(k); ui__t("\":"); ui__jstr(ui__t, v); }
static void ui__kn(const char *k, double v)       { ui__t(",\""); ui__t(k); ui__t("\":"); ui__num(ui__t, v); }
static void ui__kb(const char *k, int v)          { ui__t(",\""); ui__t(k); ui__t(v ? "\":true" : "\":false"); }
static void ui__leaf_end(void) { ui__t("}"); }
static void ui__open(const char *type) {
    ui__begin(type); ui__t(",\"c\":[");
    if (ui__g.depth + 1 < UI__MAXDEPTH) { ui__g.depth++; ui__g.nc[ui__g.depth] = 0; }
}

/* Empieza una ventana nueva (descarta lo anterior). */
static inline void ui_window(const char *title, int w, int h) {
    free(ui__g.tree); free(ui__g.state);
    memset(&ui__g, 0, sizeof ui__g);
    snprintf(ui__g.title, sizeof ui__g.title, "%s", title ? title : "spkui");
    ui__g.w = w > 0 ? (unsigned)w : 480; ui__g.h = h > 0 ? (unsigned)h : 360;
    snprintf(ui__g.theme, sizeof ui__g.theme, "light");
}
static inline void ui_theme(const char *theme /* "light" | "dark" */, const char *primary /* "#7c3aed" o NULL */) {
    snprintf(ui__g.theme, sizeof ui__g.theme, "%s", theme ? theme : "light");
    snprintf(ui__g.primary, sizeof ui__g.primary, "%s", primary ? primary : "");
}
static inline void ui_flags(unsigned flags) { ui__g.flags = flags; }   /* SPKUI_DEVTOOLS, SPKUI_NO_DMABUF… */

/* contenedores: cierra cada uno con ui_end() */
static inline void ui_row(void)  { ui__open("row"); }
static inline void ui_col(void)  { ui__open("col"); }
static inline void ui_card(void) { ui__open("card"); }
static inline void ui_end(void) {
    if (ui__g.depth > 0) { ui__t("]}"); ui__g.depth--; }
}

/* texto */
static inline void ui_h1(const char *text) { ui__begin("h1"); ui__ks("text", text); ui__leaf_end(); }
static inline void ui_h2(const char *text) { ui__begin("h2"); ui__ks("text", text); ui__leaf_end(); }
static inline void ui_h3(const char *text) { ui__begin("h3"); ui__ks("text", text); ui__leaf_end(); }
static inline void ui_p(const char *text)  { ui__begin("p");  ui__ks("text", text); ui__leaf_end(); }
static inline void ui_hr(void)             { ui__begin("hr"); ui__leaf_end(); }
/* texto que lee un estado: fmt = "Valor: {} MHz" ({} = el valor); dec = decimales (-1 = tal cual) */
static inline void ui_bind_dec(const char *key, const char *fmt, int dec) {
    ui__begin("p"); ui__ks("bind", key); ui__ks("text", fmt); if (dec >= 0) ui__kn("dec", dec); ui__leaf_end();
}
static inline void ui_bind(const char *key, const char *fmt) { ui_bind_dec(key, fmt, -1); }

/* controles */
static inline void ui_button_v(const char *id, const char *text, const char *variant /* filled|outlined|text|danger */) {
    ui__begin("button"); ui__ks("id", id); ui__ks("text", text); ui__ks("variant", variant); ui__leaf_end();
}
static inline void ui_button(const char *id, const char *text) { ui_button_v(id, text, NULL); }
/* step 0 = continuo. live = 1: avisa mientras arrastras; 0: solo al soltar */
/* Todos los atajos de abajo emiten etiquetas HTML (<input type=range>, <select>…): ver UI.md. */
static inline void ui_slider_ex(const char *id, double min, double max, double step, double value, int live) {
    ui__begin("input"); ui__ks("id", id); ui__ks("type", "range"); ui__kn("min", min); ui__kn("max", max);
    if (step > 0) ui__kn("step", step);
    ui__kn("value", value); ui__kb("live", live); ui__leaf_end();
}
static inline void ui_slider(const char *id, double min, double max, double value) { ui_slider_ex(id, min, max, 0, value, 1); }
static inline void ui_input(const char *id, const char *placeholder, const char *value) {
    ui__begin("input"); ui__ks("id", id); ui__ks("type", "text"); ui__ks("placeholder", placeholder); ui__ks("value", value ? value : ""); ui__leaf_end();
}
static inline void ui_checkbox(const char *id, const char *text, int checked) {
    ui__begin("input"); ui__ks("id", id); ui__ks("type", "checkbox"); ui__ks("text", text); ui__kb("checked", checked); ui__leaf_end();
}
/* options = "a=Uno|b=Dos|c=Tres" (valor=texto; sin "=" el valor es el texto) */
static inline void ui_select(const char *id, const char *options, const char *selected) {
    ui__begin("select"); ui__ks("id", id); ui__ks("options", options); ui__ks("value", selected); ui__leaf_end();
}
static inline void ui_progress(const char *key, double min, double max) {
    ui__begin("progress"); ui__ks("bind", key); ui__kn("min", min); ui__kn("max", max); ui__leaf_end();
}
static inline void ui_alert(const char *text, const char *variant /* NULL|success|warning|error */) {
    ui__begin("alert"); ui__ks("text", text); ui__ks("variant", variant); ui__leaf_end();
}
/* gráfica de líneas. ymin == ymax → autoescala. points = puntos que se conservan */
static inline void ui_plot(const char *id, int height_px, double ymin, double ymax, int points) {
    ui__begin("plot"); ui__ks("id", id); ui__kn("height", height_px > 0 ? height_px : 160);
    ui__kn("ymin", ymin); ui__kn("ymax", ymax); ui__kn("points", points > 0 ? points : 512); ui__leaf_end();
}
static inline void ui_canvas(const char *id, int w, int h) { ui__begin("canvas"); ui__ks("id", id); ui__kn("width", w); ui__kn("height", h); ui__leaf_end(); }
/* escape: HTML propio (lo que quieras; para dibujar luego con ui_eval) */
static inline void ui_html(const char *html) { ui__begin("html"); ui__ks("html", html); ui__leaf_end(); }

/* ── forma genérica, con los nombres de HTML (la misma en todos los lenguajes; ver UI.md) ────────────
 *   ui_tag("input",  "id=freq type=range min=430 max=440 step=0.1 value=433.9", NULL);
 *   ui_tag("button", "id=mas variant=outlined", "+1");               // text = contenido
 *   ui_tag("input",  "id=avg type=checkbox checked", "Promediar");   // atributo sin valor = true
 *   ui_open("row", "class=mi-clase"); … ui_end();                    // contenedores: div, row, col, card
 * attrs: pares clave=valor separados por espacios; valores con espacios entre comillas: placeholder="Tu nombre".
 * Un atributo o valor mal escrito NO falla aquí: ui.js lo detecta al abrir la ventana y lo avisa por stderr. */
static void ui__attrs(const char *a) {
    while (a && *a) {
        const char *k, *v; size_t kl, vl; char q;
        while (*a == ' ' || *a == '\t' || *a == '\n') a++;
        if (!*a) break;
        k = a; while (*a && *a != '=' && *a != ' ' && *a != '\t' && *a != '\n') a++;
        kl = (size_t)(a - k);
        if (*a == '=') {
            a++;
            if (*a == '"' || *a == '\'') { q = *a++; v = a; while (*a && *a != q) a++; vl = (size_t)(a - v); if (*a) a++; }
            else { v = a; while (*a && *a != ' ' && *a != '\t' && *a != '\n') a++; vl = (size_t)(a - v); }
        } else { v = "true"; vl = 4; }
        if (kl == 0 || (kl == 1 && (*k == 't' || *k == 'c'))) {      /* "t" y "c" están reservados por el árbol */
            fprintf(stderr, "[spkui-ui] atributo ignorado: nombre vacío o reservado (t, c)\n"); continue;
        }
        { char *ks = (char *)malloc(kl + 1), *vs = (char *)malloc(vl + 1), *p; int ok = 1;
          if (ks && vs) {
              memcpy(ks, k, kl); ks[kl] = 0; memcpy(vs, v, vl); vs[vl] = 0;
              for (p = ks; *p; p++) if (!((*p >= 'a' && *p <= 'z') || (*p >= 'A' && *p <= 'Z') || (*p >= '0' && *p <= '9') || *p == '_' || *p == '-')) ok = 0;
              if (ok) ui__ks(ks, vs); else fprintf(stderr, "[spkui-ui] atributo ignorado: nombre no válido \"%s\"\n", ks);
          }
          free(ks); free(vs); }
    }
}
static inline void ui_tag(const char *tag, const char *attrs, const char *text) {
    ui__begin(tag); ui__attrs(attrs); ui__ks("text", text); ui__leaf_end();
}
static inline void ui_open(const char *tag, const char *attrs) {
    ui__begin(tag); ui__attrs(attrs); ui__t(",\"c\":[");
    if (ui__g.depth + 1 < UI__MAXDEPTH) { ui__g.depth++; ui__g.nc[ui__g.depth] = 0; }
}

/* ── contenedores con llaves { } (sin ui_end) ────────────────────────────────────────────────────────
 *   UI_ROW  { ui_button("a", "A"); ui_button("b", "B"); }
 *   UI_CARD { ui_h3("Título"); UI_ROW { … } }
 *   UI_BOX("row", "class=mi-clase") { … }      // cualquier contenedor con atributos
 * Son un `for` de una sola vuelta que abre el contenedor al entrar y lo cierra al salir (C99).
 * IMPORTANTE: no uses break, continue fuera de un bucle propio, return ni goto para salir de un bloque UI_*:
 * se saltarían el cierre. (ui_run cierra los que queden abiertos, pero el árbol saldría mal anidado.) */
#define UI__CAT2(a, b) a##b
#define UI__CAT(a, b) UI__CAT2(a, b)
#define UI_BOX(tag, attrs) \
    for (int UI__CAT(ui__once_, __LINE__) = (ui_open((tag), (attrs)), 1); \
         UI__CAT(ui__once_, __LINE__); \
         UI__CAT(ui__once_, __LINE__) = (ui_end(), 0))
#define UI_DIV  UI_BOX("div", NULL)
#define UI_ROW  UI_BOX("row", NULL)
#define UI_COL  UI_BOX("col", NULL)
#define UI_CARD UI_BOX("card", NULL)

/* estados iniciales que no son de ningún widget (los de entrada ya traen el suyo) */
static void ui__st(const char *key) {
    if (ui__g.sc) ui__s(",");
    ui__g.sc = 1; ui__jstr(ui__s, key); ui__s(":");
}
static inline void ui_state_num(const char *key, double v)  { ui__st(key); ui__num(ui__s, v); }
static inline void ui_state_str(const char *key, const char *v) { ui__st(key); ui__jstr(ui__s, v ? v : ""); }
static inline void ui_state_bool(const char *key, int v)    { ui__st(key); ui__s(v ? "true" : "false"); }

static inline void ui_on(ui_cb cb, void *user) { ui__g.cb = cb; ui__g.user = user; }

/* ── lectura de datos de evento ({"v": ...}) ─────────────────────────────────────────────────────── */
static const char *ui__v(const char *data) {
    const char *p = data ? strstr(data, "\"v\":") : NULL;
    return p ? p + 4 : NULL;
}
static inline double ui_num(const char *data) { const char *p = ui__v(data); return p ? strtod(p, NULL) : 0.0; }
static inline int ui_bool(const char *data)   { const char *p = ui__v(data); return p && strncmp(p, "true", 4) == 0; }
/* Copia el texto (con escapes \" \\ \n \t básicos resueltos) en out; devuelve 1 si había texto. */
static inline int ui_str(const char *data, char *out, size_t n) {
    const char *p = ui__v(data); size_t i = 0;
    if (!n) return 0;
    out[0] = 0;
    if (!p || *p != '"') return 0;
    for (p++; *p && *p != '"' && i + 1 < n; p++) {
        if (*p == '\\' && p[1]) {
            p++;
            out[i++] = *p == 'n' ? '\n' : *p == 't' ? '\t' : *p == 'r' ? '\r' : *p;
        } else out[i++] = *p;
    }
    out[i] = 0; return 1;
}

/* ── ejecución ───────────────────────────────────────────────────────────────────────────────────── */
/* Arma la página y abre la ventana (HILO PRINCIPAL; bloquea hasta cerrarla). base_dir = carpeta base de la página (NULL = "."); ui.js lo sirve la propia DLL. */
/* Los avisos del validador de ui.js (ui:error / ui:warn) salen por stderr; el resto va a tu callback.
 * "ui:ready" SÍ llega a tu callback: la ventana está construida y ya puedes llenar gráficas (ui_plot_data) o cambiar estados. */
static void ui__tramp(const char *name, const char *data, void *user) {
    (void)user;
    if (name && strncmp(name, "ui:", 3) == 0 && strcmp(name, "ui:ready") != 0) {
        char m[768]; ui_str(data, m, sizeof m);
        fprintf(stderr, "[spkui-ui] %s: %s\n", name + 3, m);
        return;
    }
    if (ui__g.cb) ui__g.cb(name, data, ui__g.user);
}

static char *ui__html; static size_t ui__hl, ui__hc;
static void ui__h(const char *s) { ui__put(&ui__html, &ui__hl, &ui__hc, s, strlen(s)); }

static inline int ui_run(const char *base_dir) {
    char *html; int rc;
    while (ui__g.depth > 0) ui_end();
    ui__html = NULL; ui__hl = ui__hc = 0;
    ui__h("<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">"
          "<link rel=stylesheet href=\"spork.min.css\"><body><div id=app></div>"
          "<script src=\"spork.min.js\"></script><script src=\"ui.js\"></script><script>Ui.build({\"theme\":");
    ui__jstr(ui__h, ui__g.theme);
    ui__h(",\"primary\":"); ui__jstr(ui__h, ui__g.primary);   /* ui__jstr escapa lo peligroso; el color lo valida ui.js al usarlo */
    ui__h(",\"state\":{"); if (ui__g.state) ui__h(ui__g.state);
    ui__h("},\"c\":["); if (ui__g.tree) ui__h(ui__g.tree);
    ui__h("]});</script>");
    html = ui__html; ui__html = NULL;
    if (!html) return SPKUI_E_NULL_ARG;
    spkui_set_message_callback(ui__tramp, NULL);
    rc = spkui_run_html(html, ui__g.title, ui__g.w, ui__g.h, base_dir ? base_dir : ".", ui__g.flags);
    free(html);
    return rc;
}

/* ── cambios en la ventana abierta (desde tu callback o desde otro hilo) ─────────────────────────── */
static inline int ui_eval(const char *js) { return spkui_eval(js); }
static inline int ui_close(void) { return spkui_close(); }

/* Los ids/claves deben ser [A-Za-z0-9_.:-]; cualquier otro carácter se descarta al llamar a la página. */
static void ui__key(char *out, size_t n, const char *in) {
    size_t i = 0;
    for (; in && *in && i + 1 < n; in++)
        if ((*in >= '0' && *in <= '9') || (*in >= 'a' && *in <= 'z') || (*in >= 'A' && *in <= 'Z') ||
            *in == '_' || *in == '.' || *in == ':' || *in == '-') out[i++] = *in;
    out[i] = 0;
}
static inline int ui_set_num(const char *key, double v) {
    char js[256], k[96];
    ui__key(k, sizeof k, key);
    if (v != v) v = 0;
    snprintf(js, sizeof js, "Ui.set('%s',%.12g)", k, v);
    return spkui_eval(js);
}
static inline int ui_set_bool(const char *key, int v) {
    char js[256], k[96];
    ui__key(k, sizeof k, key);
    snprintf(js, sizeof js, "Ui.set('%s',%s)", k, v ? "true" : "false");
    return spkui_eval(js);
}
static inline int ui_set_str(const char *key, const char *s) {
    size_t cap = (s ? strlen(s) : 0) * 6 + strlen(key) * 6 + 64, n = 0; int rc; char *js = (char *)malloc(cap);
    const char *c;
    if (!js) return SPKUI_E_NULL_ARG;
    n += (size_t)snprintf(js + n, cap - n, "Ui.set(");
    for (int pass = 0; pass < 2; pass++) {
        c = pass == 0 ? key : (s ? s : "");
        js[n++] = '"';
        for (; *c; c++) {
            unsigned char ch = (unsigned char)*c;
            if (ch == '"' || ch == '\\') { js[n++] = '\\'; js[n++] = (char)ch; }
            else if (ch == '\n') { js[n++] = '\\'; js[n++] = 'n'; }
            else if (ch < 0x20) { n += (size_t)snprintf(js + n, cap - n, "\\u%04x", ch); }
            else js[n++] = (char)ch;
        }
        js[n++] = '"';
        if (pass == 0) js[n++] = ',';
    }
    js[n++] = ')'; js[n] = 0;
    rc = spkui_eval(js); free(js); return rc;
}
/* gráfica: sustituye los datos / añade valores (la gráfica se desplaza) */
static int ui__plot_call(const char *fn, const char *id, const double *d, int n) {
    char k[96]; size_t cap = (size_t)(n > 0 ? n : 0) * 24 + 160, len = 0; int rc, i; char *js = (char *)malloc(cap);
    if (!js) return SPKUI_E_NULL_ARG;
    ui__key(k, sizeof k, id);
    len += (size_t)snprintf(js + len, cap - len, "Ui.%s('%s',[", fn, k);
    for (i = 0; i < n; i++) {
        double v = d[i]; if (v != v) v = 0;
        len += (size_t)snprintf(js + len, cap - len, i ? ",%.6g" : "%.6g", v);
    }
    snprintf(js + len, cap - len, "])");
    rc = spkui_eval(js); free(js); return rc;
}
static inline int ui_plot_data(const char *id, const double *d, int n) { return ui__plot_call("plot", id, d, n); }
static inline int ui_plot_push(const char *id, const double *d, int n) { return ui__plot_call("push", id, d, n); }
/* temporizador en la página: cada ms llega a tu callback el evento `name` (sin datos). ui_cancel lo para. */
static inline int ui_every(const char *name, int ms) {
    char js[256], k[96];
    ui__key(k, sizeof k, name);
    snprintf(js, sizeof js, "Ui.every('%s',%d)", k, ms);
    return spkui_eval(js);
}
static inline int ui_cancel(const char *name) {
    char js[160], k[96];
    ui__key(k, sizeof k, name);
    snprintf(js, sizeof js, "Ui.cancel('%s')", k);
    return spkui_eval(js);
}

#ifdef __cplusplus
}
#endif
#endif
