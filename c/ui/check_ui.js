// check_ui.js — comprueba (1) que UI.md y el SCHEMA de ui.js dicen lo mismo y (2) el validador.
// Sin dependencias:  node check_ui.js        (sale con código 1 si algo falla)
"use strict";
const fs = require("fs"), vm = require("vm"), path = require("path");
const dir = __dirname;

// ui.js solo necesita `window` al cargarse; el validador no usa el DOM.
const win = { __state: {} };
vm.runInNewContext(fs.readFileSync(path.join(dir, "ui.js"), "utf8"), { window: win, console });
const Ui = win.Ui, SCHEMA = Ui.schema, COMMON = Ui.common;

let fails = 0, total = 0;
function ok(cond, msg) { total++; if (!cond) { fails++; console.log("FALLO  " + msg); } }

// ── 1. UI.md ↔ SCHEMA ───────────────────────────────────────────────────────────────────────────
const md = fs.readFileSync(path.join(dir, "UI.md"), "utf8");
const kindText = k => Array.isArray(k) ? k.join(" / ") : k;
function rows(block) {                                   // filas de tabla: | `nombre` | tipo | obl | desc |
  const out = {};
  block.split("\n").forEach(l => {
    if (!/^\|\s*`/.test(l)) return;
    const cells = l.split(/(?<!\\)\|/).slice(1, -1).map(c => c.trim());
    out[cells[0].replace(/`/g, "")] = { type: cells[1], req: cells[2] === "sí" };
  });
  return out;
}
// atributos comunes
{
  const sec = md.split(/^## /m).find(s => s.startsWith("Atributos comunes")) || "";
  const r = rows(sec);
  ok(JSON.stringify(Object.keys(r).sort()) === JSON.stringify(Object.keys(COMMON).sort()), "atributos comunes: UI.md = " + Object.keys(r) + " / ui.js = " + Object.keys(COMMON));
  Object.keys(COMMON).forEach(k => ok(r[k] && r[k].type === kindText(COMMON[k]), "común " + k + ": tipo distinto"));
}
// una sección ### `tag` por etiqueta
const sections = {};
md.split(/^### /m).slice(1).forEach(s => {
  const m = s.match(/^`([a-z0-9]+)`([^\n]*)\n/);
  if (m) sections[m[1]] = { head: m[2], body: s.slice(m[0].length).split(/^## /m)[0] };
});
Object.keys(SCHEMA).forEach(tag => {
  const sec = sections[tag], def = SCHEMA[tag];
  ok(!!sec, "UI.md no documenta la etiqueta <" + tag + ">");
  if (!sec) return;
  ok((/no es HTML/.test(sec.head)) === (def.html === false), "<" + tag + ">: la marca «no es HTML» no coincide con html:" + def.html);
  const r = rows(sec.body);
  if (Object.keys(r).length === 0 && /`p`/.test(sec.body)) {                        // h1/h2/h3/span: «como p»
    ok(JSON.stringify(Object.keys(def.attrs).sort()) === JSON.stringify(Object.keys(SCHEMA.p.attrs).sort()), "<" + tag + "> dice «como p» pero sus atributos difieren de los de <p>");
    return;
  }
  // los atributos comunes obligatorios (p. ej. id) aparecen en la tabla de la etiqueta aunque no estén en def.attrs
  const want = Object.assign({}, def.attrs);
  (def.req || []).forEach(k => { if (COMMON[k] !== undefined && want[k] === undefined) want[k] = COMMON[k]; });
  const a = Object.keys(want).sort(), b = Object.keys(r).sort();
  if (Object.keys(r).length || Object.keys(want).length) {
    ok(JSON.stringify(a) === JSON.stringify(b), "<" + tag + "> atributos: ui.js = [" + a + "] · UI.md = [" + b + "]");
    a.forEach(k => { if (r[k]) ok(r[k].type === kindText(want[k]), "<" + tag + "> " + k + ": tipo ui.js «" + kindText(want[k]) + "» ≠ UI.md «" + r[k].type + "»"); });
    (def.req || []).forEach(k => ok(r[k] && r[k].req, "<" + tag + "> " + k + ": debería figurar como obligatorio"));
    Object.keys(r).forEach(k => { if (r[k].req) ok((def.req || []).indexOf(k) >= 0, "<" + tag + "> " + k + ": UI.md lo marca obligatorio y ui.js no"); });
  }
});
Object.keys(sections).forEach(t => ok(SCHEMA[t], "UI.md documenta <" + t + "> que no existe en ui.js"));

// ── 2. Validador ────────────────────────────────────────────────────────────────────────────────
const V = c => Ui.validate({ c });
const msgs = c => V(c).map(i => i.level + ": " + i.msg);
const has = (list, re) => list.some(m => re.test(m));

let m = msgs([{ t: "input", id: "f", type: "range", min: 1, max: 5, stpe: 0.1 }]);
ok(has(m, /atributo desconocido "stpe".*¿Quisiste decir "step"\?/), "errata en atributo con sugerencia: " + m);
m = msgs([{ t: "button", id: "b", varient: "danger", text: "x" }]);
ok(has(m, /"varient".*"variant"/), "errata variant: " + m);
m = msgs([{ t: "input", id: "f", type: "slidr" }]);
ok(has(m, /type" valor no válido "slidr".*range/), "valor de enum no válido: " + m);
m = msgs([{ t: "slider", id: "q" }]);
ok(has(m, /etiqueta desconocida <slider>/), "etiqueta desconocida: " + m);
m = msgs([{ t: "inptu", id: "q" }]);
ok(has(m, /¿Quisiste decir "input"\?/), "errata de etiqueta con sugerencia: " + m);
m = msgs([{ t: "input", id: "n", type: "range", min: 5, max: 1 }]);
ok(has(m, /min \(5\) debe ser menor que max \(1\)/), "min>=max: " + m);
m = msgs([{ t: "input", id: "n", type: "range", step: 0 }]);
ok(has(m, /step debe ser mayor que 0/), "step<=0: " + m);
m = msgs([{ t: "input", id: "a", type: "text" }, { t: "select", id: "a", options: "x=1" }]);
ok(has(m, /id repetido: "a"/), "id repetido: " + m);
m = msgs([{ t: "input", type: "text" }]);
ok(has(m, /falta el atributo obligatorio "id"/), "falta id: " + m);
m = msgs([{ t: "progress" }]);
ok(has(m, /falta el atributo obligatorio "bind"/), "falta bind: " + m);
m = msgs([{ t: "input", id: "freq", type: "range" }, { t: "p", bind: "fre", text: "{}" }]);
ok(has(m, /bind="fre" no corresponde.*¿Quisiste decir "freq"\?/), "bind a estado inexistente: " + m);
m = msgs([{ t: "input", id: "x", type: "range", min: "abc" }]);
ok(has(m, /"min" debe ser un número/), "número no válido: " + m);
m = msgs([{ t: "p", text: "hola", c: [] }]);
ok(has(m, /no admite hijos/), "hijos en etiqueta sin hijos: " + m);
m = msgs([{ t: "input", id: "bad id", type: "text" }]);
ok(has(m, /id "bad id" no válido/), "id con espacios: " + m);
m = msgs([{ t: "button", text: "sin id" }]);
ok(has(m, /^warn: .*sin id/), "botón sin id → aviso: " + m);
// lo correcto no da problemas, y los textos se convierten
m = V([
  { t: "row", c: [{ t: "input", id: "f", type: "range", min: "430", max: "440", step: "0.1", value: "433.9", live: "true" },
                  { t: "input", id: "avg", type: "checkbox", checked: "", text: "Promediar" }] },
  { t: "p", bind: "f", text: "{} MHz", dec: "1" },
  { t: "select", id: "modo", options: "fm=FM|am=AM" },
  { t: "plot", id: "e", height: "200", ymin: "-90", ymax: "-40", points: "256" },
  { t: "progress", bind: "f", min: 430, max: 440, "class": "x", style: "margin:0" },
]);
ok(m.length === 0, "árbol correcto sin problemas: " + JSON.stringify(m));

// ── novedades: archivo, canvas con eventos, conmutador, layout ──
m = msgs([{ t: "canvas", id: "cv", events: "mouse wheell" }]);
ok(has(m, /events: "wheell" no existe.*¿Quisiste decir "wheel"\?/), "evento de canvas con errata: " + m);
m = Ui.validate({ layout: "wdie", c: [] }).map(i => i.msg);
ok(has(m, /layout "wdie" no existe.*"wide"/), "layout con errata: " + m);
m = msgs([{ t: "input", id: "f", type: "file", value: "x.mp3" }]);
ok(has(m, /input file no admite "value"/), "file con value: " + m);
m = msgs([{ t: "input", id: "t", type: "text", accept: "audio/*" }]);
ok(has(m, /accept\/multiple solo tienen efecto con type=file/), "accept fuera de file: " + m);
m = msgs([{ t: "button", id: "b", text: "x", checked: true }]);
ok(has(m, /"checked" solo tiene efecto con toggle/), "checked sin toggle: " + m);
m = msgs([{ t: "img", alt: "x" }]);
ok(has(m, /falta el atributo obligatorio "src"/), "img sin src: " + m);
m = Ui.validate({ layout: "wide", c: [
  { t: "row", c: [
    { t: "button", id: "mute", text: "M", toggle: "true", checked: "false", title: "Silencio" },
    { t: "input", id: "pista", type: "file", accept: "audio/*,.mp3", text: "Cargar…" },
    { t: "span", bind: "pista", grow: 1 },
    { t: "spacer" },
    { t: "button", id: "play", bind: "icono" } ] },
  { t: "canvas", id: "onda", fill: true, height: 140, events: "mouse wheel drop resize" },
  { t: "textarea", id: "notas", rows: 3, live: true },
  { t: "img", src: "assets/logo.png", width: 32 },
  { t: "p", bind: "mute" }, { t: "p", bind: "notas" } ], state: { icono: "▶" } });
ok(m.length === 0, "árbol con las novedades sin problemas: " + JSON.stringify(m));

// ── show, list, dialog, shortcut ──
m = msgs([{ t: "p", text: "x", show: "verr" }, { t: "input", id: "ver", type: "checkbox" }]);
ok(has(m, /show="verr" no corresponde.*¿Quisiste decir "ver"\?/), "show a estado inexistente: " + m);
m = msgs([{ t: "p", text: "x", show: "!ver" }, { t: "input", id: "ver", type: "checkbox" }]);
ok(m.length === 0, "show negado sin problemas: " + m);
m = msgs([{ t: "list", id: "l", bind: "xs" }]);
ok(has(m, /necesita hijos/), "list sin plantilla: " + m);
m = msgs([{ t: "list", id: "l", bind: "xs", c: [{ t: "input", id: "q", type: "text" }] }]);
ok(has(m, /<input> no se admite dentro de una <list>/), "campo dentro de list: " + m);
m = msgs([{ t: "list", id: "l", c: [{ t: "span", text: "{}" }] }]);
ok(has(m, /falta el atributo obligatorio "bind"/), "list sin bind: " + m);
m = msgs([{ t: "dialog", text: "Hola" }]);
ok(has(m, /falta el atributo obligatorio "show"/), "dialog sin show: " + m);
m = msgs([{ t: "shortcut", keys: "Ctlr+S", emit: "g" }]);
ok(has(m, /modificador "ctlr".*¿Quisiste decir "ctrl"\?/), "modificador con errata: " + m);
m = msgs([{ t: "shortcut", keys: "Spcae", emit: "g" }]);
ok(has(m, /tecla "spcae" no reconocida.*"space"/), "tecla con errata: " + m);
m = msgs([{ t: "shortcut", keys: "Space" }]);
ok(has(m, /falta el atributo obligatorio "emit"/), "shortcut sin emit: " + m);
m = Ui.validate({ state: { pistas: [], ajustes: false }, c: [
  { t: "button", id: "quitar", text: "fuera de la lista" },
  { t: "list", id: "pistas", bind: "pistas", empty: "Sin pistas", dir: "col", c: [
    { t: "row", c: [{ t: "span", text: "{#}. {nombre}", grow: 1 }, { t: "button", id: "quitar", text: "✕" }] } ] },
  { t: "dialog", id: "dlg", show: "ajustes", text: "Ajustes", c: [{ t: "input", id: "vol", type: "range" }] },
  { t: "p", text: "Vacía", show: "!pistas" },
  { t: "shortcut", keys: "Space, K", emit: "play" }, { t: "shortcut", keys: "Ctrl+S", emit: "guardar" },
  { t: "shortcut", keys: "Shift+Left", emit: "atras" }, { t: "shortcut", keys: "F5", emit: "r" }, { t: "shortcut", keys: "Ctrl++", emit: "zoom" } ] });
ok(m.length === 0, "árbol con list/dialog/shortcut sin problemas: " + JSON.stringify(m));

// ── tabs, table, persist ──
m = msgs([{ t: "tab", text: "x" }]);
ok(has(m, /<tab> solo va dentro de <tabs>/), "tab suelta: " + m);
m = msgs([{ t: "tabs", id: "v", c: [{ t: "p", text: "x" }] }]);
ok(has(m, /dentro de <tabs> solo van <tab>/), "otra cosa dentro de tabs: " + m);
m = msgs([{ t: "tabs", id: "v", c: [{ t: "tab", text: "A" }, { t: "tab", text: "A" }] }]);
ok(has(m, /mismo valor "A"/), "pestañas repetidas: " + m);
m = msgs([{ t: "tabs", id: "v", value: "ajustez", c: [{ t: "tab", text: "Mezcla" }, { t: "tab", text: "Ajustes", value: "ajustes" }] }]);
ok(has(m, /value "ajustez" no es ninguna pestaña.*"ajustes"/), "value de tabs con errata: " + m);
m = msgs([{ t: "tabs", id: "v" }]);
ok(has(m, /al menos una <tab>/), "tabs vacío: " + m);
m = msgs([{ t: "table", id: "t", bind: "xs" }]);
ok(has(m, /falta el atributo obligatorio "cols"/), "table sin cols: " + m);
m = msgs([{ t: "button", id: "b", text: "x", persist: true }]);
ok(has(m, /persist" solo tiene efecto en un botón con toggle/), "persist en botón normal: " + m);
m = msgs([{ t: "input", id: "f", type: "file", persist: true }]);
ok(has(m, /input file no puede recordarse/), "persist en file: " + m);
m = Ui.validate({ state: { filas: [] }, c: [
  { t: "tabs", id: "vista", value: "datos", persist: true, c: [
    { t: "tab", text: "Mezcla", c: [{ t: "input", id: "vol", type: "range", persist: true }, { t: "button", id: "mute", toggle: true, persist: true, text: "M" }] },
    { t: "tab", text: "Datos", value: "datos", c: [{ t: "table", id: "tabla", bind: "filas", cols: "nombre=Pista|bpm=BPM|info.dur=Duración", sort: true, striped: true, empty: "Nada" }] } ] },
  { t: "p", bind: "vista", text: "Pestaña: {}" },
  { t: "select", id: "tema", options: "light=Claro|dark=Oscuro", persist: "true" },
  { t: "textarea", id: "notas", persist: true },
  { t: "list", id: "lp", bind: "filas", persist: true, c: [{ t: "span", text: "{}" }] }, { t: "table", id: "tp", bind: "filas", cols: "a=A", persist: true } ] });
ok(m.length === 0, "árbol con tabs/table/persist sin problemas: " + JSON.stringify(m));

console.log((fails ? "✘ " : "✔ ") + (total - fails) + "/" + total + " comprobaciones correctas");
process.exit(fails ? 1 : 0);
