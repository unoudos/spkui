// Canal página <-> TS: la página emite con spkui_emit y TS contesta con evalJs.
import * as spkui from "../src/index.ts";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../../examples/web/echo.html", import.meta.url), "utf8");
spkui.onMessage((name, data) => {
  const payload = JSON.parse(data || "{}");
  console.log(`[TS] ${name}:`, payload);
  const resp = name === "texto" ? `Eco: ${String(payload.valor ?? "").toUpperCase()}` : `Recibí ${name}`;
  spkui.evalJs(`window.onHost(${JSON.stringify({ respuesta: resp })})`);
});
console.log("cerrada, código", spkui.run(html, { title: "Canal página <-> TS", width: 500, height: 400 }));
