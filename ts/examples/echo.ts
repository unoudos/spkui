// Canal página <-> TS: la página emite con vspk_emit y TS contesta con evalJs.
import * as vspk from "../src/index.ts";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../../examples/web/echo.html", import.meta.url), "utf8");
vspk.onMessage((name, data) => {
  const payload = JSON.parse(data || "{}");
  console.log(`[TS] ${name}:`, payload);
  const resp = name === "texto" ? `Eco: ${String(payload.valor ?? "").toUpperCase()}` : `Recibí ${name}`;
  vspk.evalJs(`window.onHost(${JSON.stringify({ respuesta: resp })})`);
});
console.log("cerrada, código", vspk.run(html, { title: "Canal página <-> TS", width: 500, height: 400 }));
