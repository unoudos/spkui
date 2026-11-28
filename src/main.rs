#![windows_subsystem = "windows"]
// vspk.exe — el programa de siempre, ahora un envoltorio mínimo sobre la librería (src/lib.rs).
fn main() -> wry::Result<()> {
    vspk::cli_main()
}
