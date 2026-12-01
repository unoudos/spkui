#![windows_subsystem = "windows"]
// spkui.exe — el programa de siempre, ahora un envoltorio mínimo sobre la librería (src/lib.rs).
fn main() -> wry::Result<()> {
    spkui::cli_main()
}
