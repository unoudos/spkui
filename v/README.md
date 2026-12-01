# spkui para V

Binding de V para la DLL de spkui (`spkui.dll` / `libspkui.so` / `libspkui.dylib`). Carga la librería en
tiempo de ejecución (`dl`), sin enlazar ni compilador de C extra. Misma API que el resto de bindings
(`spkui_dll.h`): `load`, `version`, `on_message`, `eval`, `close`, `run`, `open`, `open_config`.

La librería se busca en: `SPKUI_DLL`, junto al ejecutable, `./lib`, `../target/release` (desarrollo).

## Probar (desde esta carpeta, con spkui.dll compilada en ../target/release)

    v -path ".|@vlib|@vmodules" run examples/contador.v

## Usar en tu proyecto

Copia `spkui/` a `~/.vmodules/spkui` (o añade esta carpeta a `-path`) y usa `import spkui`.
`run()` bloquea hasta cerrar la ventana y debe llamarse desde el hilo principal.
