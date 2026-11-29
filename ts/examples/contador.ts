import * as vspk from "../src/index.ts";

let n = 0;
const html = `<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="vspk_emit('mas', {})">+1</button>
<button onclick="vspk_emit('reset', {})">Reset</button>
</body>`;

console.log(vspk.version());
vspk.onMessage((name) => {
  n = name === "mas" ? n + 1 : 0;
  vspk.evalJs(`document.getElementById('n').textContent = ${n}`);
});
console.log("cerrada, código", vspk.run(html, { title: "Contador (vspk como DLL)", width: 360, height: 260 }));
