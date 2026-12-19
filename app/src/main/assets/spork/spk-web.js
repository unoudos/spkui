// El compilador de spk (el mismo de spk.exe, compilado a wasm) dentro del WebView.
//   Spk.build(src, { entry, read })  -> { code }   página HTML lista para mostrar
//   Spk.check(src, { entry, read })              lanza Error con los mensajes de spk
// read(ruta) devuelve el texto de un archivo de la app (imports, .ui.json) o null si no existe.
// Se genera spork/spk.wasm con tools/make-spk.mjs.
(function (root) {
  'use strict';
  var mod = null;

  function load() {
    if (mod) return mod;
    var x = new XMLHttpRequest();
    x.open('GET', '/__spk.wasm', false);
    x.overrideMimeType('text/plain; charset=x-user-defined'); // síncrono y en binario
    x.send();
    if (x.status !== 200) throw new Error('no se pudo cargar spk.wasm');
    var t = x.responseText, b = new Uint8Array(t.length);
    for (var i = 0; i < t.length; i++) b[i] = t.charCodeAt(i) & 255;
    mod = new WebAssembly.Module(b);
    return mod;
  }

  function norm(p) {
    var out = [];
    p.split('/').forEach(function (s) {
      if (s === '' || s === '.') return;
      if (s === '..' && out.length && out[out.length - 1] !== '..') out.pop(); else out.push(s);
    });
    return out.join('/');
  }

  // WASI mínimo (solo lectura): la carpeta de la app es ".", la salida se recoge en texto
  function run(args, read) {
    var m = load(), enc = new TextEncoder(), mem, cache = {}, open = {}, next = 4;
    var out = { 1: [], 2: [] };
    function dv() { return new DataView(mem.buffer); }
    function u8() { return new Uint8Array(mem.buffer); }
    function str(p, n) { return new TextDecoder().decode(u8().slice(p, p + n)); }
    function file(name) {
      var k = norm(name);
      if (!(k in cache)) { var t = k ? read(k) : null; cache[k] = t === null || t === undefined ? null : enc.encode(t); }
      return cache[k];
    }
    function stat(p, type, size) { u8().fill(0, p, p + 64); dv().setUint8(p + 16, type); dv().setBigUint64(p + 32, BigInt(size), true); }
    var argv = ['spk'].concat(args).map(function (a) { return enc.encode(a + '\0'); });
    function Exit(c) { this.code = c; }
    var w = {
      args_sizes_get: function (c, s) { dv().setUint32(c, argv.length, true); dv().setUint32(s, argv.reduce(function (n, a) { return n + a.length; }, 0), true); return 0; },
      args_get: function (av, buf) { argv.forEach(function (a) { dv().setUint32(av, buf, true); av += 4; u8().set(a, buf); buf += a.length; }); return 0; },
      environ_sizes_get: function (c, s) { dv().setUint32(c, 0, true); dv().setUint32(s, 0, true); return 0; },
      environ_get: function () { return 0; },
      clock_time_get: function (id, pr, p) { dv().setBigUint64(p, BigInt(Math.round(Date.now())) * 1000000n, true); return 0; },
      random_get: function (p, n) { crypto.getRandomValues(u8().subarray(p, p + n)); return 0; },
      fd_prestat_get: function (fd, p) { if (fd !== 3) return 8; dv().setUint8(p, 0); dv().setUint32(p + 4, 1, true); return 0; },
      fd_prestat_dir_name: function (fd, p) { u8()[p] = 46; return 0; },
      fd_fdstat_get: function (fd, p) { u8().fill(0, p, p + 24); dv().setUint8(p, fd === 3 ? 3 : fd > 3 ? 4 : 2); dv().setBigUint64(p + 8, 0xffffffffn, true); dv().setBigUint64(p + 16, 0xffffffffn, true); return 0; },
      fd_fdstat_set_flags: function () { return 0; },
      path_open: function (d, df, p, n, oflags, r1, r2, ff, res) {
        if (oflags & 9) return 2; // crear o truncar: no se escribe
        var f = file(str(p, n));
        if (!f) return 44;
        open[next] = { data: f, pos: 0 };
        dv().setUint32(res, next++, true);
        return 0;
      },
      path_filestat_get: function (d, fl, p, n, res) {
        var name = str(p, n);
        if (norm(name) === '') { stat(res, 3, 0); return 0; }
        var f = file(name);
        if (!f) return 44;
        stat(res, 4, f.length); return 0;
      },
      fd_filestat_get: function (fd, p) { var h = open[fd]; stat(p, h ? 4 : fd === 3 ? 3 : 2, h ? h.data.length : 0); return 0; },
      fd_read: function (fd, iov, n, res) {
        var h = open[fd], t = 0;
        if (h) for (var i = 0; i < n; i++) {
          var p = dv().getUint32(iov + 8 * i, true), l = dv().getUint32(iov + 8 * i + 4, true);
          var c = h.data.subarray(h.pos, h.pos + l); u8().set(c, p); h.pos += c.length; t += c.length;
          if (c.length < l) break;
        }
        dv().setUint32(res, t, true); return 0;
      },
      fd_write: function (fd, iov, n, res) {
        var t = 0;
        for (var i = 0; i < n; i++) {
          var p = dv().getUint32(iov + 8 * i, true), l = dv().getUint32(iov + 8 * i + 4, true);
          (out[fd] || out[2]).push(u8().slice(p, p + l)); t += l;
        }
        dv().setUint32(res, t, true); return 0;
      },
      fd_close: function (fd) { delete open[fd]; return 0; },
      sched_yield: function () { return 0; },
      proc_exit: function (c) { throw new Exit(c); }
    };
    WebAssembly.Module.imports(m).forEach(function (i) { if (i.module === 'wasi_snapshot_preview1' && !w[i.name]) w[i.name] = function () { return 52; }; });
    var inst = new WebAssembly.Instance(m, { wasi_snapshot_preview1: w, spk: { rs_call: function () { return 0; }, rs_fetch: function () { return 0; } } });
    mem = inst.exports.memory;
    var code = 0, trap = '';
    try { inst.exports._start(); }
    catch (e) { if (e instanceof Exit) code = e.code; else { code = 1; trap = String(e && e.message || e); } }
    function text(a) { var d = new TextDecoder(), s = ''; a.forEach(function (c) { s += d.decode(c, { stream: true }); }); return s + d.decode(); }
    var err = text(out[2]).trim();
    if (code !== 0) throw new Error(err || trap || 'spk terminó con código ' + code);
    return text(out[1]);
  }

  function withMain(src, o) {
    var entry = norm(o.entry || 'app.sb');
    return { entry: entry, read: function (p) { return p === entry ? src : o.read ? o.read(p) : null; } };
  }

  var api = {
    build: function (src, o) { var f = withMain(src, o || {}); return { code: run(['html', f.entry, '--stdout', '--min'], f.read) }; },
    check: function (src, o) { var f = withMain(src, o || {}); run(['check', f.entry], f.read); }
  };
  if (typeof module !== 'undefined' && module.exports) { api._setModule = function (m) { mod = m; }; module.exports = api; }
  else root.Spk = api;

  // <script type="text/sb" src="main.sb"> (o con el código dentro): compila y sustituye la página
  function autorun() {
    var t = document.querySelector('script[type="text/sb"]');
    if (!t) return;
    function get(u) {
      try {
        var x = new XMLHttpRequest(); x.open('GET', u, false); x.send();
        return x.status === 200 || (x.status === 0 && x.responseText) ? x.responseText : null;
      } catch (e) { return null; }
    }
    function fail(msg) {
      var pre = document.createElement('pre');
      pre.style.cssText = 'color:#ff7b72;background:#111;padding:12px;white-space:pre-wrap';
      pre.textContent = msg;
      document.body.appendChild(pre);
    }
    var src = t.getAttribute('src');
    var code = src ? get(src) : t.textContent;
    if (code === null) return fail('No puedo leer ' + src);
    var base = src ? src.replace(/[^\/]*$/, '') : '';
    try {
      var r = api.build(code, {
        entry: src ? src.slice(base.length) : 'app.sb',
        read: function (p) { return get(base + p); }
      });
      var title = document.title, html = r.code;
      if (title) {
        var safe = title.replace(/&/g, '&amp;').replace(/</g, '&lt;');
        html = html.replace(/<title>[\s\S]*?<\/title>/, function () { return '<title>' + safe + '</title>'; });
      }
      document.open(); document.write(html); document.close();
    } catch (e) { fail(String(e && e.message || e)); }
  }
  if (typeof document !== 'undefined' && document.querySelector) {
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', autorun); else autorun();
  }
})(this);
