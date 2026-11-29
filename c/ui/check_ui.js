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

console.log((fails ? "✘ " : "✔ ") + (total - fails) + "/" + total + " comprobaciones correctas");
process.exit(fails ? 1 : 0);
