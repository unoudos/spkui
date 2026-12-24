// spkui — aspecto tipo Windows en Linux (ver winlook.rs).
(function () {
  'use strict';
  if (window.top !== window) return;
  const TITLEBAR = __TITLEBAR__;
  const H = 32;
  const send = cmd => window.ipc.postMessage(JSON.stringify({ cmd }));

  // Estilo de la página. Con :where() la especificidad es mínima: cualquier regla de la app gana.
  const css = `
:where(html) { font-family: "Segoe UI", Selawik, Inter, "Noto Sans", sans-serif; font-size: 16px; }
:where(button, input, select, textarea) { font-family: inherit; font-size: 14px; }
:where(button, input[type=button], input[type=submit], input[type=reset], select) {
  appearance: none; -webkit-appearance: none; min-height: 32px; padding: 4px 12px; color: #1a1a1a;
  background: #fdfdfd; border: 1px solid #d1d1d1; border-bottom-color: #bbb; border-radius: 4px; }
:where(button, input[type=button], input[type=submit], input[type=reset], select):where(:hover) { background: #f5f5f5; }
:where(button, input[type=button], input[type=submit], input[type=reset]):where(:active) { background: #ececec; }
:where(select) { padding-right: 28px; background-repeat: no-repeat; background-position: right 10px center;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%23555'/%3E%3C/svg%3E"); }
:where(input:not([type]), input[type=text], input[type=password], input[type=email], input[type=number], input[type=search], textarea) {
  appearance: none; -webkit-appearance: none; min-height: 32px; box-sizing: border-box; padding: 4px 10px; color: #1a1a1a;
  background: #fff; border: 1px solid #d1d1d1; border-bottom-color: #868686; border-radius: 4px; }
:where(input:not([type=checkbox], [type=radio], [type=range]), textarea):where(:focus) { outline: none; border-bottom: 2px solid #005fb8; }
:where(input[type=checkbox], input[type=radio], input[type=range], progress) { accent-color: #005fb8; }
::-webkit-scrollbar { width: 14px; height: 14px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb { background: #8a8a8a; border: 4px solid transparent; background-clip: content-box; border-radius: 8px; }
::-webkit-scrollbar-thumb:hover { border-width: 3px; background-color: #6e6e6e; }
` + (TITLEBAR ? `
:root { --spkui-titlebar: ${H}px; }
:where(html) { box-sizing: border-box; padding-top: var(--spkui-titlebar); min-height: 100%; }
` : '');

  // La barra vive en un shadow DOM: el CSS de la app no la toca.
  const bar = `
<style>
  :host { all: initial; }
  .bar { position: fixed; top: 0; left: 0; right: 0; height: ${H}px; display: flex; background: #f3f3f3; color: #1a1a1a;
    font: 12px "Segoe UI", Selawik, Inter, "Noto Sans", sans-serif; user-select: none; -webkit-user-select: none; z-index: 2147483646; }
  .title { flex: 1; padding: 0 12px; line-height: ${H}px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .b { width: 46px; display: flex; align-items: center; justify-content: center; }
  .b:hover { background: #e5e5e5; }
  .b.x:hover { background: #c42b1c; color: #fff; }
  svg { width: 10px; height: 10px; fill: none; stroke: currentColor; }
  .e { position: fixed; z-index: 2147483647; }
  .n { top: 0; left: 8px; right: 8px; height: 4px; cursor: n-resize; }
  .s { bottom: 0; left: 8px; right: 8px; height: 5px; cursor: s-resize; }
  .w { left: 0; top: 8px; bottom: 8px; width: 5px; cursor: w-resize; }
  .e.r { right: 0; top: 8px; bottom: 8px; width: 4px; cursor: e-resize; }
  .nw, .ne, .sw, .se { width: 8px; height: 8px; }
  .nw { top: 0; left: 0; cursor: nw-resize; } .ne { top: 0; right: 0; cursor: ne-resize; }
  .sw { bottom: 0; left: 0; cursor: sw-resize; } .se { bottom: 0; right: 0; cursor: se-resize; }
</style>
<div class="bar"><div class="title"></div>
  <div class="b" data-c="wl:min" title="Minimizar"><svg viewBox="0 0 10 10"><path d="M0 5.5h10"/></svg></div>
  <div class="b" data-c="wl:max" title="Maximizar"><svg viewBox="0 0 10 10"><rect x=".5" y=".5" width="9" height="9"/></svg></div>
  <div class="b x" data-c="wl:close" title="Cerrar"><svg viewBox="0 0 10 10"><path d="M0 0l10 10M10 0L0 10"/></svg></div>
</div>
<div class="e n" data-d="n"></div><div class="e s" data-d="s"></div><div class="e w" data-d="w"></div><div class="e r" data-d="e"></div>
<div class="e nw" data-d="nw"></div><div class="e ne" data-d="ne"></div><div class="e sw" data-d="sw"></div><div class="e se" data-d="se"></div>`;

  function init() {
    const style = document.createElement('style');
    style.textContent = css;
    const head = document.head || document.documentElement;
    head.insertBefore(style, head.firstChild);   // la primera: las hojas de la app van después y ganan
    if (!TITLEBAR) return;

    const host = document.createElement('spkui-titlebar');
    const root = host.attachShadow({ mode: 'open' });
    root.innerHTML = bar;
    document.documentElement.appendChild(host);

    const title = root.querySelector('.title');
    const sync = () => { title.textContent = document.title; };
    sync();
    new MutationObserver(sync).observe(head, { subtree: true, childList: true, characterData: true });

    root.addEventListener('mousedown', e => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      const edge = e.target.closest('[data-d]');
      if (edge) send('wl:resize:' + edge.dataset.d);
      else if (!e.target.closest('[data-c]')) send(e.detail === 2 ? 'wl:max' : 'wl:drag');
    });
    root.addEventListener('click', e => {
      const b = e.target.closest('[data-c]');
      if (b) send(b.dataset.c);
    });

    // Rust avisa al cambiar el tamaño: sin bordes al maximizar, sin barra en pantalla completa.
    window.__spkui_wl_state = (max, full) => {
      host.style.display = full ? 'none' : '';
      document.documentElement.style.setProperty('--spkui-titlebar', full ? '0px' : H + 'px');
      root.querySelectorAll('.e').forEach(n => { n.style.display = max ? 'none' : ''; });
    };
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init); else init();
})();
