// proc.rs — proc("assets/x.exe" | "x.py"): procesos hijo que la página lanza y con los que habla por líneas.
//
//   __spkui.invoke('procOpen',  { path })      → id            (solo ficheros dentro de la carpeta de la app)
//   __spkui.invoke('procSend',  { id, line })  → true          (escribe la línea en el stdin del hijo)
//   __spkui.invoke('procClose', { id })        → true          (mata el proceso)
//   El hijo empuja a la página, por postMessage: { __spkui_proc: id, k: 'out' | 'err', line }  y al terminar  { __spkui_proc: id, k: 'exit', code }.
//
// Mismo protocolo que el backend Bun (spk_proc_* en emitter_web): la página usa __spkWeb.proc igual en los dos.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;

struct Entry {
    child: Arc<Mutex<Child>>,
    stdin: Option<ChildStdin>,
}

struct Inner {
    next:  u64,
    procs: HashMap<u64, Entry>,
}

pub struct ProcBridge {
    base:    PathBuf,                    // carpeta de la app (la de la página y sus assets)
    eval_tx: Mutex<Sender<String>>,
    inner:   Mutex<Inner>,
}

impl ProcBridge {
    pub fn new(base: PathBuf, eval_tx: Sender<String>) -> Self {
        ProcBridge { base, eval_tx: Mutex::new(eval_tx), inner: Mutex::new(Inner { next: 1, procs: HashMap::new() }) }
    }

    pub fn handle(self: &Arc<Self>, cmd: &str, v: &Value) -> Option<Result<Value, String>> {
        Some(match cmd {
            "procOpen"  => self.open(v["path"].as_str().unwrap_or("")),
            "procSend"  => self.send(v["id"].as_u64().unwrap_or(0), v["line"].as_str().unwrap_or("")),
            "procClose" => self.close(v["id"].as_u64().unwrap_or(0)),
            _ => return None,
        })
    }

    fn push(&self, js: String) {
        let _ = self.eval_tx.lock().unwrap().send(js);
    }

    fn open(self: &Arc<Self>, path: &str) -> Result<Value, String> {
        if path.is_empty() { return Err("proc: falta la ruta".into()); }
        let base = self.base.canonicalize().map_err(|e| format!("proc: carpeta de la app: {e}"))?;
        // proc("assets/calc") sin extensión: .exe en Windows, el binario sin extensión en Linux/macOS, o .py (misma página en todas las plataformas)
        let direct = base.join(path);
        let cands: Vec<PathBuf> = if direct.extension().is_some() { vec![direct] } else {
            let mut v = vec![]; if cfg!(windows) { v.push(direct.with_extension("exe")); } else { v.push(direct.clone()); }
            v.push(direct.with_extension("py")); v };
        let file = cands.iter().find(|c| c.is_file()).and_then(|c| c.canonicalize().ok())
            .ok_or_else(|| format!("proc: no existe {path}"))?;
        if !file.starts_with(&base) { return Err(format!("proc: solo ficheros dentro de la carpeta de la app: {path}")); }
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let mut cmd = match ext.as_str() {
            "py" => { if let Some(uv) = find_in_path(if cfg!(windows) { "uv.exe" } else { "uv" }) {
                // uv instala solo las dependencias de la cabecera "# /// script" del .py
                let mut c = Command::new(uv); c.args(["run", "-q", "--no-project"]).arg(&file).env("PYTHONUNBUFFERED", "1").env("PYTHONIOENCODING", "utf-8"); c
            } else { let mut c = Command::new(if cfg!(windows) { "python" } else { "python3" }); c.arg("-u").arg(&file).env("PYTHONIOENCODING", "utf-8"); c } }
            "js" | "ts" | "mjs" => { let mut c = Command::new("bun"); c.arg("run").arg(&file); c }
            "sh" | "bash" => { let mut c = Command::new("bash"); c.arg(&file); c }   // Linux/macOS: no hace falta bit de ejecución
            _ => Command::new(&file),
        };
        cmd.current_dir(&base)
            .env("SPORK_SCRIPT_DIR", &base)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; cmd.creation_flags(0x08000000); }   // sin consola propia
        eprintln!("[proc] lanzando {:?} (carpeta {})", cmd, base.display());
        let mut child = cmd.spawn().map_err(|e| { eprintln!("[proc] ERROR al lanzar {path}: {e}"); format!("proc: no se pudo lanzar {path}: {e}") })?;
        eprintln!("[proc] proceso lanzado, pid {}", child.id());
        let stdin = child.stdin.take();
        let out = child.stdout.take();
        let err = child.stderr.take();

        let id = { let mut g = self.inner.lock().unwrap(); let id = g.next; g.next += 1;
            let child = Arc::new(Mutex::new(child));
            g.procs.insert(id, Entry { child: child.clone(), stdin });
            // hilo que espera la salida: primero vacía stdout/stderr y luego avisa
            let me = self.clone();
            let readers: Vec<_> = [(out.map(|s| Box::new(s) as Box<dyn Read + Send>), "out"), (err.map(|s| Box::new(s) as Box<dyn Read + Send>), "err")]
                .into_iter().filter_map(|(s, k)| s.map(|s| (s, k)))
                .map(|(s, k)| { let me = me.clone(); thread::spawn(move || me.pump(id, k, s)) }).collect();
            thread::spawn(move || {
                let code = loop {
                    if let Ok(Some(st)) = child.lock().unwrap().try_wait() { break st.code().unwrap_or(-1); }
                    thread::sleep(std::time::Duration::from_millis(30));
                };
                for r in readers { let _ = r.join(); }
                me.inner.lock().unwrap().procs.remove(&id);
                eprintln!("[proc {id}] terminó con código {code}");
                me.push(format!("window.postMessage({{__spkui_proc:{id},k:\"exit\",code:{code}}},'*')"));
            });
            id
        };
        Ok(json!(id))
    }

    fn pump(&self, id: u64, k: &str, s: Box<dyn Read + Send>) {
        let mut rd = BufReader::new(s);
        let mut buf: Vec<u8> = Vec::new();
        loop {
            buf.clear();
            match rd.read_until(b'\n', &mut buf) { Ok(0) | Err(_) => break, Ok(_) => {} }
            while matches!(buf.last(), Some(b'\n') | Some(b'\r')) { buf.pop(); }
            let line = String::from_utf8_lossy(&buf).into_owned();
            eprintln!("[proc {id}] {k}: {line}");
            let lit = serde_json::to_string(&line).unwrap_or_else(|_| "\"\"".into());
            self.push(format!("window.postMessage({{__spkui_proc:{id},k:\"{k}\",line:{lit}}},'*')"));
        }
    }

    fn send(&self, id: u64, line: &str) -> Result<Value, String> {
        let mut g = self.inner.lock().unwrap();
        let Some(e) = g.procs.get_mut(&id) else { return Ok(json!(false)); };
        let Some(si) = e.stdin.as_mut() else { return Ok(json!(false)); };
        eprintln!("[proc {id}] enviando {} bytes", line.len());
        let mut s = line.to_string();
        if !s.ends_with('\n') { s.push('\n'); }
        si.write_all(s.as_bytes()).map_err(|e| format!("proc: {e}"))?;
        si.flush().map_err(|e| format!("proc: {e}"))?;
        Ok(json!(true))
    }

    fn close(&self, id: u64) -> Result<Value, String> {
        let g = self.inner.lock().unwrap();
        if let Some(e) = g.procs.get(&id) { let _ = e.child.lock().unwrap().kill(); }
        Ok(json!(true))
    }
}


fn find_in_path(name: &str) -> Option<std::path::PathBuf> {
    let var = std::env::var_os("PATH")?;
    std::env::split_paths(&var).map(|d| d.join(name)).find(|p| p.is_file())
}
