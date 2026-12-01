// launcher.rs — pantalla de inicio de spkui en el escritorio (doble clic sin argumentos):
//   lista de recientes (un archivo de texto, una ruta por línea) y apertura de archivos / editor.
// Solo usa std: la lógica de la lista se prueba sin compilar el resto de spkui.

use std::path::{Path, PathBuf};

const MAX_RECIENTES: usize = 12;

/// Carpeta de datos de spkui: %APPDATA%\spkui (Windows) · ~/.config/spkui (resto).
pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.unwrap_or_else(std::env::temp_dir).join("spkui")
}

fn fichero(dir: &Path) -> PathBuf { dir.join("recent.txt") }

fn leer(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(fichero(dir)).unwrap_or_default()
        .lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

/// Recientes que todavía existen, el más nuevo primero.
pub fn recent_load_from(dir: &Path) -> Vec<String> {
    leer(dir).into_iter().filter(|p| Path::new(p).is_file()).take(MAX_RECIENTES).collect()
}

pub fn recent_push_to(dir: &Path, path: &str) {
    let mut v: Vec<String> = leer(dir).into_iter().filter(|p| !p.eq_ignore_ascii_case(path)).collect();
    v.insert(0, path.to_string());
    v.truncate(MAX_RECIENTES);
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(fichero(dir), v.join("\n"));
}

pub fn recent_load() -> Vec<String> { recent_load_from(&data_dir()) }

fn ext(p: &str) -> String {
    Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}
pub fn es_abrible(p: &str) -> bool { matches!(ext(p).as_str(), "wsk" | "htx" | "htv" | "spk" | "html" | "htm") }
pub fn es_editable(p: &str) -> bool { matches!(ext(p).as_str(), "htx" | "htv" | "spk" | "html" | "htm" | "js" | "ts" | "css" | "json" | "txt" | "md") }

/// Abre el archivo en una ventana de spkui (otro proceso) o, con edit=true, en el editor de spkui (`spkui --edit`). Solo tipos de spkui y archivos que existen.
pub fn abrir(path: &str, edit: bool) -> Result<(), String> {
    // el editor también abre los archivos auxiliares de una app (.js .ts .css .json .txt .md); ejecutar solo los tipos de spkui
    if !edit && !es_abrible(path) { return Err("tipo de archivo no soportado (.wsk .htx .htv .spk .html)".into()); }
    if edit && !es_editable(path) { return Err("este tipo de archivo no se edita".into()); }
    let p = Path::new(path);
    if !p.is_file() { return Err("el archivo no existe".into()); }
    let dir = p.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    if edit {
        if !es_editable(path) { return Err("un .wsk no se edita".into()); }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let r = std::process::Command::new(exe).arg("--edit").arg(path).current_dir(dir).spawn();
        r.map_err(|e| format!("no se pudo abrir el editor: {e}"))?;
    } else {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        std::process::Command::new(exe).arg(path).current_dir(dir).spawn()
            .map_err(|e| format!("no se pudo abrir: {e}"))?;
    }
    if es_abrible(path) { recent_push_to(&data_dir(), path); }   // los auxiliares (.js .css…) no ensucian la lista de recientes
    Ok(())
}

/// Quita una ruta de la lista de recientes (no toca el archivo).
pub fn recent_remove_from(dir: &Path, path: &str) {
    let v: Vec<String> = leer(dir).into_iter().filter(|p| !p.eq_ignore_ascii_case(path)).collect();
    let _ = std::fs::write(fichero(dir), v.join("\n"));
}

/// Borra el archivo del disco (solo tipos de spkui) y lo quita de recientes.
pub fn eliminar(path: &str) -> Result<(), String> {
    if !es_abrible(path) { return Err("tipo de archivo no soportado".into()); }
    let p = Path::new(path);
    if !p.is_file() { return Err("el archivo no existe".into()); }
    std::fs::remove_file(p).map_err(|e| format!("no se pudo eliminar: {e}"))?;
    recent_remove_from(&data_dir(), path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("spkui_test_{}_{}", nombre, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn tipos() {
        assert!(es_abrible("a.HTX") && es_abrible("b.wsk") && es_abrible("c:\\x\\d.htv") && es_abrible("e.spk"));
        assert!(!es_abrible("f.exe") && !es_abrible("g.bat") && !es_abrible("h") && !es_abrible("i.htx.exe"));
        assert!(es_editable("a.htx") && !es_editable("a.wsk"));
    }

    #[test]
    fn recientes_orden_dedupe_y_limite() {
        let dir = tmp("rec");
        let datos = tmp("datos");
        let mut rutas = Vec::new();
        for i in 0..15 {
            let f = datos.join(format!("a{i}.htx"));
            std::fs::write(&f, "x").unwrap();
            rutas.push(f.to_string_lossy().to_string());
        }
        for r in &rutas { recent_push_to(&dir, r); }
        let l = recent_load_from(&dir);
        assert_eq!(l.len(), 12);                 // límite
        assert_eq!(l[0], rutas[14]);             // el último abierto, primero
        recent_push_to(&dir, &rutas[10]);        // reabrir uno: sube al principio, sin duplicarse
        let l = recent_load_from(&dir);
        assert_eq!(l[0], rutas[10]);
        assert_eq!(l.iter().filter(|x| **x == rutas[10]).count(), 1);
        std::fs::remove_file(&rutas[10]).unwrap();   // los que ya no existen desaparecen
        assert!(!recent_load_from(&dir).contains(&rutas[10]));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&datos);
    }

    #[test]
    fn eliminar_y_quitar() {
        let dir = tmp("elim");
        let f = dir.join("x.htx");
        std::fs::write(&f, "x").unwrap();
        let s = f.to_string_lossy().to_string();
        recent_push_to(&dir, &s);
        recent_remove_from(&dir, &s);
        assert!(recent_load_from(&dir).is_empty() && f.exists());
        assert!(eliminar("C:\\Windows\\notepad.exe").is_err());
        assert!(eliminar(dir.join("no.htx").to_str().unwrap()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn abrir_rechaza_lo_ajeno() {
        assert!(abrir("C:\\Windows\\System32\\cmd.exe", false).is_err());
        assert!(abrir("no_existe.htx", false).is_err());
        assert!(abrir("no_existe.htx", true).is_err());
    }
}
