//! Aspecto tipo Windows en Linux (opcional): `SPKUI_WIN_LOOK=1` o `"win_look": true` en el JSON de la ventana.
//! Quita la decoración del sistema, pone una barra de título en HTML y da a los controles un estilo común.
//! En Windows/macOS/móvil no hace nada.

pub(crate) fn enabled(from_config: bool) -> bool {
    cfg!(target_os = "linux")
        && (from_config || std::env::var("SPKUI_WIN_LOOK").map(|v| v == "1").unwrap_or(false))
}

/// Script de inicio con la barra de título y el CSS.
pub(crate) fn script(titlebar: bool) -> String {
    include_str!("winlook.js").replace("__TITLEBAR__", if titlebar { "true" } else { "false" })
}

/// Ajustes de GTK (menús, diálogos y texto). Llamar con GTK ya iniciado (después de crear el bucle).
#[cfg(target_os = "linux")]
pub(crate) fn gtk_settings() {
    use gtk::prelude::*;
    if let Some(s) = gtk::Settings::default() {
        s.set_gtk_decoration_layout(Some(":minimize,maximize,close"));
        s.set_gtk_xft_antialias(1);
        s.set_gtk_xft_hinting(1);
        s.set_gtk_xft_hintstyle(Some("hintslight"));
    }
}

/// Órdenes `wl:*` que manda la barra de título.
#[cfg(target_os = "linux")]
pub(crate) fn command(window: &tao::window::Window, cmd: &str) {
    use gtk::prelude::*;
    use tao::platform::unix::WindowExtUnix;
    use tao::window::ResizeDirection as D;
    let _ = match cmd {
        "wl:drag" => window.drag_window(),
        "wl:min" => { window.set_minimized(true); Ok(()) }
        "wl:max" => { window.set_maximized(!window.is_maximized()); Ok(()) }
        // Igual que la X del sistema: emite CloseRequested y respeta on_close
        "wl:close" => { window.gtk_window().close(); Ok(()) }
        _ => {
            let dir = match cmd.strip_prefix("wl:resize:") {
                Some("n") => D::North, Some("s") => D::South, Some("e") => D::East, Some("w") => D::West,
                Some("ne") => D::NorthEast, Some("nw") => D::NorthWest,
                Some("se") => D::SouthEast, Some("sw") => D::SouthWest,
                _ => return,
            };
            window.drag_resize_window(dir)
        }
    };
}
