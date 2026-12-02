//! spkui::ui — capa declarativa de widgets para Rust (mismo vocabulario que ui.js / spkui.ui de Python).
//!
//! ```no_run
//! use spkui::ui;
//! fn main() {
//!     ui::window("Contador", 360, 260);
//!     ui::col(&[], || {
//!         ui::h1("Contador", &[]);
//!         ui::bind("n", "{}", &[]);
//!         ui::button("mas", "+1", &[]);
//!     });
//!     ui::state("n", 0);
//!     let mut n = 0;
//!     ui::on("mas", move |_| { n += 1; ui::set("n", n); });
//!     ui::run().unwrap();
//! }
//! ```
//! `run` bloquea hasta cerrar la ventana y va en el hilo principal. Atributos: pares `("clave", json!(valor))`.
pub use serde_json::json;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Handler = Arc<Mutex<dyn FnMut(Option<Value>) + Send>>;
pub type Attr<'a> = (&'a str, Value);

struct G {
    title: String, w: u32, h: u32, theme: String, primary: String, flags: u32,
    state: Map<String, Value>,
    stack: Vec<Vec<Value>>,
    handlers: HashMap<String, Handler>,
}
static G_: Mutex<Option<G>> = Mutex::new(None);

fn g<R>(f: impl FnOnce(&mut G) -> R) -> R {
    let mut l = G_.lock().unwrap_or_else(|e| e.into_inner());
    let s = l.get_or_insert_with(|| G {
        title: "spkui".into(), w: 480, h: 360, theme: "light".into(), primary: String::new(), flags: 0,
        state: Map::new(), stack: vec![vec![]], handlers: HashMap::new(),
    });
    f(s)
}

pub fn window(title: &str, width: u32, height: u32) { g(|s| { s.title = title.into(); s.w = width; s.h = height; }) }
pub fn theme(name: &str, primary: &str) { g(|s| { s.theme = name.into(); s.primary = primary.into(); }) }
pub fn flags(f: u32) { g(|s| s.flags = f) }
pub fn state(key: &str, value: impl Into<Value>) { g(|s| { s.state.insert(key.into(), value.into()); }) }

fn node(t: &str, text: Option<&str>, attrs: &[Attr]) -> Value {
    let mut m = Map::new();
    m.insert("t".into(), json!(t));
    if let Some(x) = text { m.insert("text".into(), json!(x)); }
    for (k, v) in attrs { if !v.is_null() { m.insert((*k).into(), v.clone()); } }
    Value::Object(m)
}
fn add(n: Value) { g(|s| s.stack.last_mut().unwrap().push(n)) }

/// Elemento cualquiera del vocabulario (hoja).
pub fn tag(name: &str, text: Option<&str>, attrs: &[Attr]) { add(node(name, text, attrs)) }

/// Contenedor: lo que se declare dentro de `f` cuelga de él.
pub fn container(name: &str, attrs: &[Attr], f: impl FnOnce()) {
    g(|s| s.stack.push(vec![]));
    f();
    let kids = g(|s| s.stack.pop().unwrap());
    let mut n = node(name, None, attrs);
    n["c"] = Value::Array(kids);
    add(n);
}
pub fn div(a: &[Attr], f: impl FnOnce()) { container("div", a, f) }
pub fn row(a: &[Attr], f: impl FnOnce()) { container("row", a, f) }
pub fn col(a: &[Attr], f: impl FnOnce()) { container("col", a, f) }
pub fn card(a: &[Attr], f: impl FnOnce()) { container("card", a, f) }

pub fn h1(text: &str, a: &[Attr]) { tag("h1", Some(text), a) }
pub fn h2(text: &str, a: &[Attr]) { tag("h2", Some(text), a) }
pub fn h3(text: &str, a: &[Attr]) { tag("h3", Some(text), a) }
pub fn p(text: &str, a: &[Attr]) { tag("p", Some(text), a) }
pub fn span(text: &str, a: &[Attr]) { tag("span", Some(text), a) }
pub fn hr(a: &[Attr]) { tag("hr", None, a) }
pub fn bind(key: &str, fmt: &str, a: &[Attr]) {
    let mut v = vec![("bind", json!(key))]; v.extend(a.iter().cloned()); tag("p", Some(fmt), &v)
}
pub fn button(id: &str, text: &str, a: &[Attr]) {
    let mut v = vec![("id", json!(id))]; v.extend(a.iter().cloned()); tag("button", Some(text), &v)
}
pub fn slider(id: &str, min: f64, max: f64, value: f64, a: &[Attr]) {
    let mut v = vec![("id", json!(id)), ("type", json!("range")), ("min", json!(min)), ("max", json!(max)), ("value", json!(value)), ("live", json!(true))];
    v.extend(a.iter().cloned()); tag("input", None, &v)
}
pub fn input(id: &str, placeholder: &str, a: &[Attr]) {
    let mut v = vec![("id", json!(id)), ("type", json!("text")), ("placeholder", json!(placeholder)), ("value", json!(""))];
    v.extend(a.iter().cloned()); tag("input", None, &v)
}
pub fn checkbox(id: &str, text: &str, checked: bool, a: &[Attr]) {
    let mut v = vec![("id", json!(id)), ("type", json!("checkbox")), ("checked", json!(checked))];
    v.extend(a.iter().cloned()); tag("input", Some(text), &v)
}
/// `options`: "a=Uno|b=Dos" o "Uno|Dos".
pub fn select(id: &str, options: &str, a: &[Attr]) {
    let mut v = vec![("id", json!(id)), ("options", json!(options))]; v.extend(a.iter().cloned()); tag("select", None, &v)
}
pub fn progress(bind: &str, min: f64, max: f64, a: &[Attr]) {
    let mut v = vec![("bind", json!(bind)), ("min", json!(min)), ("max", json!(max))]; v.extend(a.iter().cloned()); tag("progress", None, &v)
}
pub fn alert(text: &str, a: &[Attr]) { tag("alert", Some(text), a) }
pub fn plot(id: &str, height: u32, a: &[Attr]) {
    let mut v = vec![("id", json!(id)), ("height", json!(height)), ("ymin", json!(0)), ("ymax", json!(0)), ("points", json!(512))];
    v.extend(a.iter().cloned()); tag("plot", None, &v)
}
pub fn canvas(id: &str, w: u32, h: u32, a: &[Attr]) {
    let mut v = vec![("id", json!(id)), ("width", json!(w)), ("height", json!(h))]; v.extend(a.iter().cloned()); tag("canvas", None, &v)
}
pub fn html(code: &str, a: &[Attr]) {
    let mut v = vec![("html", json!(code))]; v.extend(a.iter().cloned()); tag("html", None, &v)
}

/// Manejador del widget `id` (recibe `Some(valor)` si el evento trae `v`). `"*"` = todos los demás.
pub fn on(id: &str, f: impl FnMut(Option<Value>) + Send + 'static) {
    g(|s| { s.handlers.insert(id.into(), Arc::new(Mutex::new(f))); })
}

fn dispatch(name: &str, data: &str) {
    let v: Value = serde_json::from_str(data).unwrap_or(Value::Null);
    let val = v.get("v").cloned();
    if name.starts_with("ui:") && name != "ui:ready" {
        eprintln!("[spkui-ui] {}: {}", &name[3..], val.map(|x| x.to_string()).unwrap_or_default());
        return;
    }
    let h = g(|s| s.handlers.get(name).or_else(|| s.handlers.get("*")).cloned());
    if let Some(h) = h { if let Ok(mut f) = h.lock() { f(val) } }
}

fn esc(s: String) -> String { s.replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026") }

/// HTML de la ventana (para depurar).
pub fn page() -> String {
    let tree = g(|s| json!({"theme": s.theme, "primary": s.primary, "state": s.state, "c": s.stack[0]}));
    format!("<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\">\
<link rel=stylesheet href=\"spork.min.css\"><body><div id=app></div><script src=\"spork.min.js\"></script><script src=\"ui.js\"></script>\
<script>Ui.build({});</script>", esc(tree.to_string()))
}

/// Abre la ventana y bloquea hasta cerrarla (hilo principal).
pub fn run() -> Result<(), crate::Error> {
    crate::on_message(|n, d| dispatch(n, d));
    let (t, w, h, f) = g(|s| (s.title.clone(), s.w, s.h, s.flags));
    crate::run_html(&page(), &crate::Options { title: t, width: w, height: h,
        devtools: f & 1 != 0, frameless: f & 2 != 0, always_on_top: f & 4 != 0, ..Default::default() })
}

// cambios en la ventana abierta
pub fn set(key: &str, value: impl Into<Value>) -> bool { crate::eval(&format!("Ui.set({},{})", json!(key), value.into())) }
pub fn plot_data(id: &str, data: &[f64]) -> bool { crate::eval(&format!("Ui.plot({},{})", json!(id), json!(data))) }
pub fn push(id: &str, v: f64) -> bool { crate::eval(&format!("Ui.push({},{})", json!(id), v)) }
pub fn every(name: &str, ms: u32) -> bool { crate::eval(&format!("Ui.every({},{})", json!(name), ms)) }
pub fn cancel(name: &str) -> bool { crate::eval(&format!("Ui.cancel({})", json!(name))) }
