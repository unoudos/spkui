import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'src'))   # usar el spkui del repo sin instalar
# Prueba de fetch() sin CORS: example.com no manda Access-Control-Allow-Origin, así que un navegador normal
# bloquearía esta petición. En spkui debe llegar el HTML, con el código de estado real y las cabeceras remotas.
import spkui

HTML = """<!doctype html><meta charset=utf-8>
<body style="font:16px sans-serif;margin:20px">
<button onclick="probar()">fetch('https://example.com')</button>
<pre id=out>(pulsa el botón)</pre>
<script>
async function probar() {
  const out = document.getElementById('out');
  try {
    const r = await fetch('https://example.com', {headers: {'Referer': 'https://example.org/'}});
    const t = await r.text();
    out.textContent = 'status ' + r.status + ' · content-type ' + r.headers.get('content-type') +
                      ' · ' + t.length + ' bytes\\n\\n' + t.slice(0, 200);
    const r404 = await fetch('https://example.com/no-existe');
    out.textContent += '\\n\\n/no-existe → status ' + r404.status + ' · ok=' + r404.ok;
  } catch (e) { out.textContent = 'ERROR: ' + e; }
}
</script></body>"""

spkui.run(HTML, title="fetch sin CORS", width=640, height=420)
