// spkui_ipc.rs — servidor de gestión de ventanas multiplataforma
//
// Linux/macOS : Unix socket en /tmp/spkui.sock
// Windows     : Named pipe  en \\.\pipe\spkui

use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, serde::Serialize, serde::Deserialize, Debug)]
pub struct WindowInfo {
    pub id:    u32,
    pub title: String,
    pub x:     i32,
    pub y:     i32,
    pub w:     u32,
    pub h:     u32,
    pub file:  String,
}

pub type Registry = Arc<Mutex<HashMap<u32, WindowInfo>>>;

pub fn new_registry() -> Registry {
    Arc::new(Mutex::new(HashMap::new()))
}

#[derive(Debug)]
pub enum IpcMsg {
    Register(WindowInfo),
    Unregister(u32),
    List,
    Focus(u32),
    Send { to: u32, payload: Value },
    Broadcast(Value),
    Snap { id: u32, pos: String },
    Move { id: u32, x: i32, y: i32 },
    Resize { id: u32, w: u32, h: u32 },
    Poll,
}

fn parse_msg(line: &str) -> Option<IpcMsg> {
    let v: Value = serde_json::from_str(line).ok()?;
    match v["cmd"].as_str()? {
        "register"   => {
            let info = serde_json::from_value(v["info"].clone()).ok()?;
            Some(IpcMsg::Register(info))
        }
        "unregister" => Some(IpcMsg::Unregister(v["id"].as_u64()? as u32)),
        "list"       => Some(IpcMsg::List),
        "focus"      => Some(IpcMsg::Focus(v["id"].as_u64()? as u32)),
        "send"       => Some(IpcMsg::Send {
            to:      v["to"].as_u64()? as u32,
            payload: v["payload"].clone(),
        }),
        "broadcast"  => Some(IpcMsg::Broadcast(v["payload"].clone())),
        "snap"       => Some(IpcMsg::Snap {
            id:  v["id"].as_u64()? as u32,
            pos: v["pos"].as_str()?.to_string(),
        }),
        "move"   => Some(IpcMsg::Move {
            id: v["id"].as_u64()? as u32,
            x:  v["x"].as_i64()? as i32,
            y:  v["y"].as_i64()? as i32,
        }),
        "resize" => Some(IpcMsg::Resize {
            id: v["id"].as_u64()? as u32,
            w:  v["w"].as_u64()? as u32,
            h:  v["h"].as_u64()? as u32,
        }),
        "poll" => Some(IpcMsg::Poll),
        _ => None,
    }
}

pub type NotifyTx = std::sync::mpsc::Sender<Value>;
pub type NotifyChannels = Arc<Mutex<HashMap<u32, NotifyTx>>>;

pub fn new_notify_channels() -> NotifyChannels {
    Arc::new(Mutex::new(HashMap::new()))
}

#[cfg(unix)]
pub fn start_server(
    registry: Registry,
    channels: NotifyChannels,
    eval_tx:  std::sync::mpsc::Sender<String>,
) {
    use std::os::unix::net::UnixListener;
    let sock_path = "/tmp/spkui.sock";
    let _ = std::fs::remove_file(sock_path);

    std::thread::spawn(move || {
        let listener = match UnixListener::bind(sock_path) {
            Ok(l) => l,
            Err(_) => return,
        };
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue; };
            let registry = registry.clone();
            let channels = channels.clone();
            let eval_tx  = eval_tx.clone();
            std::thread::spawn(move || {
                handle_client_unix(stream, registry, channels, eval_tx);
            });
        }
    });
}

#[cfg(unix)]
fn handle_client_unix(
    stream:   std::os::unix::net::UnixStream,
    registry: Registry,
    channels: NotifyChannels,
    eval_tx:  std::sync::mpsc::Sender<String>,
) {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::mpsc;

    let (notify_tx, notify_rx) = mpsc::channel::<serde_json::Value>();
    let mut writer = stream.try_clone().unwrap();
    let reader     = BufReader::new(stream);
    let mut client_id: Option<u32> = None;

    for line in reader.lines() {
        let Ok(line) = line else { break; };
        let Some(msg) = parse_msg(&line) else { continue; };

        if let IpcMsg::Register(ref info) = msg {
            channels.lock().unwrap().insert(info.id, notify_tx.clone());
        }

        // Drain emits pendientes antes de la respuesta
        while let Ok(emit) = notify_rx.try_recv() {
            if let Ok(json) = serde_json::to_string(&emit) {
                let _ = writeln!(writer, "{}", json);
            }
        }

        let response = handle_msg(msg, &registry, &channels, &eval_tx, &mut client_id);
        if let Some(resp) = response {
            let _ = writeln!(writer, "{}", resp);
        }
    }

    if let Some(id) = client_id {
        registry.lock().unwrap().remove(&id);
        channels.lock().unwrap().remove(&id);
        let js = format!("window.postMessage({{__spkui_wm:'unregister',id:{}}},'*')", id);
        let _ = eval_tx.send(js);
    }
}

#[cfg(windows)]
pub fn start_server(
    registry: Registry,
    channels: NotifyChannels,
    eval_tx:  std::sync::mpsc::Sender<String>,
) {
    std::thread::spawn(move || {
        loop {
            let pipe = match tokio_pipe_server() {
                Ok(p) => p,
                Err(_) => return,
            };
            let registry = registry.clone();
            let channels = channels.clone();
            let eval_tx  = eval_tx.clone();
            std::thread::spawn(move || {
                handle_client_pipe(pipe, registry, channels, eval_tx);
            });
        }
    });
}

#[cfg(windows)]
fn tokio_pipe_server() -> std::io::Result<std::fs::File> {
    use std::os::windows::io::FromRawHandle;
    use winapi::um::namedpipeapi::CreateNamedPipeW;
    use winapi::um::winbase::*;
    

    let pipe_name: Vec<u16> = "\\\\.\\pipe\\spkui\0".encode_utf16().collect();
    let handle = unsafe {
        CreateNamedPipeW(
            pipe_name.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT,
            PIPE_UNLIMITED_INSTANCES,
            65536, 65536, 0, std::ptr::null_mut(),
        )
    };
    if handle == winapi::um::handleapi::INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }
    unsafe { winapi::um::namedpipeapi::ConnectNamedPipe(handle, std::ptr::null_mut()); }
    Ok(unsafe { std::fs::File::from_raw_handle(handle as _) })
}

#[cfg(windows)]
fn handle_client_pipe(
    pipe:     std::fs::File,
    registry: Registry,
    channels: NotifyChannels,
    eval_tx:  std::sync::mpsc::Sender<String>,
) {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::mpsc;

    let (notify_tx, notify_rx) = mpsc::channel::<serde_json::Value>();
    let mut writer = pipe.try_clone().unwrap();
    let reader     = BufReader::new(pipe);
    let mut client_id: Option<u32> = None;

    for line in reader.lines() {
        let Ok(line) = line else { break; };
        let Some(msg) = parse_msg(&line) else { continue; };

        if let IpcMsg::Register(ref info) = msg {
            channels.lock().unwrap().insert(info.id, notify_tx.clone());
        }

        // Drain: escribir emits pendientes al pipe ANTES de responder
        while let Ok(emit) = notify_rx.try_recv() {
            if let Ok(json) = serde_json::to_string(&emit) {
                let _ = writeln!(writer, "{}", json);
            }
        }

        let response = handle_msg(msg, &registry, &channels, &eval_tx, &mut client_id);
        if let Some(resp) = response {
            let _ = writeln!(writer, "{}", resp);
        }
    }

    if let Some(id) = client_id {
        registry.lock().unwrap().remove(&id);
        channels.lock().unwrap().remove(&id);
        let js = format!("window.postMessage({{__spkui_wm:'unregister',id:{}}},'*')", id);
        let _ = eval_tx.send(js);
    }
}

fn handle_msg(
    msg:       IpcMsg,
    registry:  &Registry,
    channels:  &NotifyChannels,
    eval_tx:   &std::sync::mpsc::Sender<String>,
    client_id: &mut Option<u32>,
) -> Option<String> {
    match msg {
        IpcMsg::Register(info) => {
            let id = info.id;
            *client_id = Some(id);
            registry.lock().unwrap().insert(id, info);
            let js = format!("window.postMessage({{__spkui_wm:'registered',id:{}}},'*')", id);
            let _ = eval_tx.send(js);
            Some(json!({"ok": true, "id": id}).to_string())
        }
        IpcMsg::Unregister(id) => {
            registry.lock().unwrap().remove(&id);
            channels.lock().unwrap().remove(&id);
            Some(json!({"ok": true}).to_string())
        }
        IpcMsg::List => {
            let list: Vec<WindowInfo> = list_windows(registry);
            Some(serde_json::to_string(&json!({"ok": true, "windows": list})).unwrap_or_default())
        }
        IpcMsg::Focus(id) => Some(wm_dispatch(id, WmCmd::Focus, channels)),
        IpcMsg::Send { to, payload } => {
            if let Some(tx) = channels.lock().unwrap().get(&to) {
                let _ = tx.send(payload.clone());
            }
            let js = format!("window.postMessage({{__spkui_msg:{}}},'*')", serde_json::to_string(&payload).unwrap_or_default());
            let _ = eval_tx.send(js);
            Some(json!({"ok": true}).to_string())
        }
        IpcMsg::Broadcast(payload) => {
            let js = format!("window.postMessage({{__spkui_msg:{}}},'*')", serde_json::to_string(&payload).unwrap_or_default());
            let _ = eval_tx.send(js);
            for tx in channels.lock().unwrap().values() {
                let _ = tx.send(payload.clone());
            }
            Some(json!({"ok": true}).to_string())
        }
        IpcMsg::Snap { id, pos } => Some(wm_dispatch(id, WmCmd::Snap(pos), channels)),
        IpcMsg::Move { id, x, y } => Some(wm_dispatch(id, WmCmd::Move { x, y }, channels)),
        IpcMsg::Resize { id, w, h } => Some(wm_dispatch(id, WmCmd::Resize { w, h }, channels)),
        // Poll: devuelve todos los emits pendientes en una sola respuesta JSON
        // Python llama esto cada ~50ms para recibir eventos del JS sin bloquear
        IpcMsg::Poll => {
            // El drain se hace en el loop antes de llamar handle_msg,
            // así que aquí solo respondemos OK — los emits ya fueron escritos
            Some(json!({"ok": true, "type": "poll"}).to_string())
        }
    }
}

// ── Gestión de ventanas: move / resize / snap / focus ───────────────────────────────────────────
//
// Cada proceso spkui = una ventana. Su id es el PID del proceso (único entre procesos, sin coordinar).
// · register_own() la apunta en el registro compartido <tmp>/spkui_win/<pid>.json y abre un listener TCP
//   local (127.0.0.1:puerto) por proceso, con el puerto en ese fichero.
// · `list` junta el registro en memoria (clientes que hacen "register") con ese directorio, descartando
//   los procesos que ya no responden.
// · focus/move/resize/snap: si el id es esta ventana → se encola un WmCmd que aplica el bucle de eventos
//   (main.rs); si es de otro proceso spkui → se reenvía a su listener; si no existe → {"ok":false}.

#[derive(Debug, Clone)]
pub enum WmCmd {
    Focus,
    Move   { x: i32, y: i32 },
    Resize { w: u32, h: u32 },
    Snap(String),
}

struct Own {
    info:  Mutex<WindowInfo>,
    wm_tx: Mutex<std::sync::mpsc::Sender<WmCmd>>,
    port:  u16,
}

static OWN: std::sync::OnceLock<Own> = std::sync::OnceLock::new();

fn reg_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("spkui_win")
}

fn reg_file(id: u32) -> std::path::PathBuf {
    reg_dir().join(format!("{id}.json"))
}

fn write_own_file() {
    let Some(own) = OWN.get() else { return; };
    let info = own.info.lock().unwrap().clone();
    let mut v = serde_json::to_value(&info).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        o.insert("port".into(), json!(own.port));
    }
    let _ = std::fs::create_dir_all(reg_dir());
    let _ = std::fs::write(reg_file(info.id), v.to_string());
}

/// Registra la ventana de este proceso (id = PID). Llamar una vez, con la ventana ya creada.
pub fn register_own(info: WindowInfo, wm_tx: std::sync::mpsc::Sender<WmCmd>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").ok();
    let port = listener.as_ref().and_then(|l| l.local_addr().ok()).map(|a| a.port()).unwrap_or(0);
    if OWN.set(Own { info: Mutex::new(info), wm_tx: Mutex::new(wm_tx), port }).is_err() {
        return;
    }
    write_own_file();
    if let Some(l) = listener {
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(stream) = stream else { continue; };
                std::thread::spawn(move || serve_forwarded(stream));
            }
        });
    }
}

/// Actualiza posición/tamaño en el registro (para que `list` los devuelva al día).
pub fn update_own_geometry(x: i32, y: i32, w: u32, h: u32) {
    let Some(own) = OWN.get() else { return; };
    {
        let mut i = own.info.lock().unwrap();
        if i.x == x && i.y == y && i.w == w && i.h == h { return; }
        i.x = x; i.y = y; i.w = w; i.h = h;
    }
    write_own_file();
}

/// Borra la entrada del registro (al cerrar la ventana).
pub fn unregister_own() {
    if let Some(own) = OWN.get() {
        let id = own.info.lock().unwrap().id;
        let _ = std::fs::remove_file(reg_file(id));
    }
}

fn own_id() -> Option<u32> {
    OWN.get().map(|o| o.info.lock().unwrap().id)
}

fn wm_json(id: u32, cmd: &WmCmd) -> String {
    match cmd {
        WmCmd::Focus            => json!({"cmd": "focus",  "id": id}),
        WmCmd::Move { x, y }    => json!({"cmd": "move",   "id": id, "x": x, "y": y}),
        WmCmd::Resize { w, h }  => json!({"cmd": "resize", "id": id, "w": w, "h": h}),
        WmCmd::Snap(pos)        => json!({"cmd": "snap",   "id": id, "pos": pos}),
    }.to_string()
}

/// Manda un mensaje a la ventana `id` de OTRO proceso spkui y devuelve su respuesta.
fn forward(id: u32, line: &str) -> Option<String> {
    use std::io::{BufRead, BufReader, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;
    let text = std::fs::read_to_string(reg_file(id)).ok()?;
    let port = serde_json::from_str::<Value>(&text).ok()?["port"].as_u64()? as u16;
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let stream = match TcpStream::connect_timeout(&addr, Duration::from_millis(300)) {
        Ok(s) => s,
        Err(_) => { let _ = std::fs::remove_file(reg_file(id)); return None; }   // proceso muerto → entrada obsoleta
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut w = stream.try_clone().ok()?;
    writeln!(w, "{}", line).ok()?;
    let mut resp = String::new();
    BufReader::new(stream).read_line(&mut resp).ok()?;
    let resp = resp.trim().to_string();
    if resp.is_empty() { None } else { Some(resp) }
}

/// Atiende un mensaje reenviado por otro proceso spkui (solo comandos de ventana y comprobación de vida).
fn serve_forwarded(stream: std::net::TcpStream) {
    use std::io::{BufRead, BufReader, Write};
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
    let Ok(mut w) = stream.try_clone() else { return; };
    let mut line = String::new();
    if BufReader::new(stream).read_line(&mut line).is_err() { return; }
    let resp = match parse_msg(line.trim()) {
        Some(IpcMsg::Focus(_))                => apply_local(WmCmd::Focus),
        Some(IpcMsg::Move { x, y, .. })       => apply_local(WmCmd::Move { x, y }),
        Some(IpcMsg::Resize { w, h, .. })     => apply_local(WmCmd::Resize { w, h }),
        Some(IpcMsg::Snap { pos, .. })        => apply_local(WmCmd::Snap(pos)),
        Some(IpcMsg::Poll)                    => json!({"ok": true}).to_string(),   // comprobación de vida
        _                                     => json!({"ok": false, "error": "comando no soportado"}).to_string(),
    };
    let _ = writeln!(w, "{}", resp);
}

fn apply_local(cmd: WmCmd) -> String {
    match OWN.get() {
        Some(own) if own.wm_tx.lock().unwrap().send(cmd).is_ok() => json!({"ok": true}).to_string(),
        _ => json!({"ok": false, "error": "ventana no disponible"}).to_string(),
    }
}

/// Comando de ventana sobre ESTA ventana (para `__spkui.invoke('winMove'…)` desde la propia página).
pub fn own_wm(cmd: WmCmd) -> Result<(), String> {
    match OWN.get() {
        Some(own) => own.wm_tx.lock().unwrap().send(cmd).map_err(|_| "ventana no disponible".to_string()),
        None => Err("ventana no disponible".to_string()),
    }
}

/// Resuelve un comando de ventana para `id`: esta ventana, la de otro proceso spkui, o un cliente registrado.
fn wm_dispatch(id: u32, cmd: WmCmd, channels: &NotifyChannels) -> String {
    if own_id() == Some(id) {
        return apply_local(cmd);
    }
    if let Some(r) = forward(id, &wm_json(id, &cmd)) {
        return r;
    }
    // Compatibilidad: cliente registrado con ese id (recibe el aviso por su canal, como antes).
    if let Some(tx) = channels.lock().unwrap().get(&id) {
        let msg = match &cmd {
            WmCmd::Focus           => json!({"__spkui_wm": "focus"}),
            WmCmd::Move { x, y }   => json!({"__spkui_wm": "move", "x": x, "y": y}),
            WmCmd::Resize { w, h } => json!({"__spkui_wm": "resize", "w": w, "h": h}),
            WmCmd::Snap(pos)       => json!({"__spkui_wm": "snap", "pos": pos}),
        };
        let _ = tx.send(msg);
        return json!({"ok": true}).to_string();
    }
    json!({"ok": false, "error": "ventana no encontrada"}).to_string()
}

/// `list`: clientes registrados + ventanas spkui vivas del registro compartido.
fn list_windows(registry: &Registry) -> Vec<WindowInfo> {
    let mut out: Vec<WindowInfo> = registry.lock().unwrap().values().cloned().collect();
    if let Ok(rd) = std::fs::read_dir(reg_dir()) {
        for e in rd.flatten() {
            let Some(id) = e.path().file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse::<u32>().ok()) else { continue; };
            if out.iter().any(|w| w.id == id) { continue; }
            if own_id() == Some(id) {
                if let Some(own) = OWN.get() { out.push(own.info.lock().unwrap().clone()); }
                continue;
            }
            // vivo = responde al ping en su listener (si no, `forward` borra la entrada)
            if forward(id, "{\"cmd\":\"poll\"}").is_none() { continue; }
            if let Ok(t) = std::fs::read_to_string(e.path()) {
                if let Ok(info) = serde_json::from_str::<WindowInfo>(&t) { out.push(info); }
            }
        }
    }
    out.sort_by_key(|w| w.id);
    out
}

#[allow(dead_code)]
pub struct IpcClient {
    #[cfg(unix)]
    stream: std::os::unix::net::UnixStream,
    #[cfg(windows)]
    pipe:   std::fs::File,
}

impl IpcClient {
    #[cfg(unix)]
    pub fn connect() -> Option<Self> {
        std::os::unix::net::UnixStream::connect("/tmp/spkui.sock").ok().map(|stream| IpcClient { stream })
    }

    #[cfg(windows)]
    pub fn connect() -> Option<Self> {
        use std::os::windows::io::FromRawHandle;
        let name: Vec<u16> = "\\\\.\\pipe\\spkui\0".encode_utf16().collect();
        let handle = unsafe {
            winapi::um::fileapi::CreateFileW(
                name.as_ptr(),
                winapi::um::winnt::GENERIC_READ | winapi::um::winnt::GENERIC_WRITE,
                0, std::ptr::null_mut(),
                winapi::um::fileapi::OPEN_EXISTING,
                0, std::ptr::null_mut(),
            )
        };
        if handle == winapi::um::handleapi::INVALID_HANDLE_VALUE {
            return None;
        }
        Some(IpcClient { pipe: unsafe { std::fs::File::from_raw_handle(handle as _) } })
    }

    pub fn send(&mut self, msg: &Value) -> Option<Value> {
        use std::io::{BufRead, BufReader, Write};
        let line = serde_json::to_string(msg).ok()? + "\n";

        #[cfg(unix)]
        {
            self.stream.write_all(line.as_bytes()).ok()?;
            let mut reader = BufReader::new(self.stream.try_clone().ok()?);
            let mut resp = String::new();
            reader.read_line(&mut resp).ok()?;
            serde_json::from_str(resp.trim()).ok()
        }

        #[cfg(windows)]
        {
            self.pipe.write_all(line.as_bytes()).ok()?;
            let mut reader = BufReader::new(self.pipe.try_clone().ok()?);
            let mut resp = String::new();
            reader.read_line(&mut resp).ok()?;
            serde_json::from_str(resp.trim()).ok()
        }
    }
}

#[allow(dead_code)]
pub fn is_server_running() -> bool {
    IpcClient::connect().is_some()
}

#[allow(dead_code)]
pub fn ipc_socket_path() -> &'static str {
    #[cfg(unix)]    { "/tmp/spkui.sock" }
    #[cfg(windows)] { "\\\\.\\pipe\\spkui" }
}