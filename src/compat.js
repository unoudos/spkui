// spkui — capa de compatibilidad entre motores (WebView2/Chromium, WebKitGTK, WKWebView).
// Se inyecta antes que el código de la página. Todo es condicional: si el motor ya trae la función, no se toca nada.
(function () {
  'use strict';
  const has = (o, k) => k in o;

  // ── 1. Rellenos mínimos para WebKit antiguo (WebKitGTK < 2.38 ≈ Safari 15.4) ──
  if (!Array.prototype.at) Object.defineProperty(Array.prototype, 'at', { value(i) { i = Math.trunc(i) || 0; if (i < 0) i += this.length; return this[i]; }, writable: true, configurable: true });
  if (!String.prototype.at) Object.defineProperty(String.prototype, 'at', { value(i) { i = Math.trunc(i) || 0; if (i < 0) i += this.length; return i < 0 || i >= this.length ? undefined : this[i]; }, writable: true, configurable: true });
  if (!String.prototype.replaceAll) Object.defineProperty(String.prototype, 'replaceAll', { value(a, b) { return a instanceof RegExp ? this.replace(a, b) : this.split(a).join(typeof b === 'function' ? b() : b); }, writable: true, configurable: true });
  if (!Object.hasOwn) Object.hasOwn = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
  if (!window.structuredClone) window.structuredClone = v => JSON.parse(JSON.stringify(v));
  if (!(window.crypto && crypto.randomUUID) && window.crypto) crypto.randomUUID = () => '10000000-1000-4000-8000-100000000000'.replace(/[018]/g, c => (c ^ crypto.getRandomValues(new Uint8Array(1))[0] & 15 >> c / 4).toString(16));

  // ── 2. File System Access (showOpenFilePicker / showSaveFilePicker) con los diálogos nativos de spkui ──
  // WebKit no los tiene. Solo texto (readFile/writeFile de spkui).
  const V = () => window.__spkui;
  const abort = () => new DOMException('The user aborted a request.', 'AbortError');
  const base = p => String(p).split(/[\\/]/).pop();
  function handleFor(path) {
    return {
      kind: 'file', name: base(path), path,
      async getFile() { return new File([String(await V().readFile(path))], base(path)); },
      async createWritable() {
        let buf = '';
        return {
          async write(d) { buf += (d && d.type === 'write') ? d.data : (typeof d === 'string' ? d : await new Response(d).text()); },
          async close() { await V().writeFile(path, buf); },
          async abort() { buf = ''; },
        };
      },
      async queryPermission() { return 'granted'; }, async requestPermission() { return 'granted'; },
      async isSameEntry(o) { return !!o && o.path === path; },
    };
  }
  const exts = o => (o && o.types || []).flatMap(t => Object.values(t.accept || {}).flat()).map(e => String(e).replace(/^\./, ''));
  if (!window.showOpenFilePicker) window.showOpenFilePicker = async function (opts) {
    if (!V() || !V().dialog) throw new DOMException('showOpenFilePicker no disponible', 'NotSupportedError');
    const f = await V().dialog({ kind: 'open', title: 'Abrir', filter: exts(opts) });
    if (!f) throw abort();
    return [handleFor(String(f))];
  };
  if (!window.showSaveFilePicker) window.showSaveFilePicker = async function (opts) {
    if (!V() || !V().dialog) throw new DOMException('showSaveFilePicker no disponible', 'NotSupportedError');
    const f = await V().dialog({ kind: 'save', title: 'Guardar como', name: (opts && opts.suggestedName) || '', filter: exts(opts) });
    if (!f) throw abort();
    return handleFor(String(f));
  };

  // ── 3. color-mix(in srgb, var(--x) N%, transparent) para motores sin color-mix (Safari < 16.2, WebKitGTK antiguo) ──
  // Reescribe las hojas de estilo sustituyendo la mezcla por rgba() ya resuelta; se repite si cambia el tema.
  let supports = true;
  try { supports = CSS.supports('color', 'color-mix(in srgb, red 50%, transparent)'); } catch (e) { supports = true; }
  if (!supports) {
    const RE = /color-mix\(\s*in\s+srgb\s*,\s*([^,]+?)\s+(\d+(?:\.\d+)?)%\s*,\s*transparent\s*\)/g;
    const originals = new Map();          // elemento <style> generado → texto original
    const cache = new Map();
    function resolve(c, pct) {
      const probe = document.createElement('span');
      probe.style.cssText = 'position:absolute;visibility:hidden;color:' + c;
      document.documentElement.appendChild(probe);
      const rgb = getComputedStyle(probe).color; probe.remove();
      const m = rgb.match(/[\d.]+/g) || [0, 0, 0];
      const a = (m.length > 3 ? +m[3] : 1) * (pct / 100);
      return 'rgba(' + (+m[0]) + ',' + (+m[1]) + ',' + (+m[2]) + ',' + +a.toFixed(3) + ')';
    }
    const rewrite = txt => txt.replace(RE, (_, c, p) => resolve(c, +p));
    function apply() {
      for (const [el, src] of originals) el.textContent = rewrite(src);
    }
    async function init() {
      for (const n of Array.from(document.querySelectorAll('style, link[rel=stylesheet]'))) {
        if (n.dataset && n.dataset.spkuiCm) continue;
        let txt = '';
        try { txt = n.tagName === 'STYLE' ? n.textContent : await (await fetch(n.href)).text(); } catch (e) { continue; }
        if (txt.indexOf('color-mix') < 0) continue;
        const st = document.createElement('style'); st.dataset.spkuiCm = '1';
        n.after(st); originals.set(st, txt);
        if (n.tagName === 'STYLE') n.textContent = ''; else n.disabled = true;
        if (n.tagName === 'STYLE') n.dataset.spkuiCm = '1';
      }
      apply();
    }
    const go = () => init();
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', go); else go();
    let t = 0;
    new MutationObserver(() => { clearTimeout(t); t = setTimeout(apply, 60); })
      .observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'data-theme', 'style'] });
  }
})();
