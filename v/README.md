# vspk para V

Binding de V para la DLL de vspk (`vspk.dll` / `libvspk.so` / `libvspk.dylib`). Carga la librería en
tiempo de ejecución (`dl`), sin enlazar ni compilador de C extra. Misma API que el resto de bindings
(`vspk_dll.h`): `load`, `version`, `on_message`, `eval`, `close`, `run`, `open`, `open_config`.

La librería se busca en: `VSPK_DLL`, junto al ejecutable, `./lib`, `../target/release` (desarrollo).

## Probar (desde esta carpeta, con vspk.dll compilada en ../target/release)

    v -path ".|@vlib|@vmodules" run examples/contador.v

## Usar en tu proyecto

Copia `vspk/` a `~/.vmodules/vspk` (o añade esta carpeta a `-path`) y usa `import vspk`.
`run()` bloquea hasta cerrar la ventana y debe llamarse desde el hilo principal.
