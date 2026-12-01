// cargo run --release --example contador
use std::sync::atomic::{AtomicI32, Ordering};

static N: AtomicI32 = AtomicI32::new(0);

fn main() -> Result<(), spkui::Error> {
    spkui::on_message(|name, _data| {
        let n = if name == "mas" { N.fetch_add(1, Ordering::SeqCst) + 1 } else { N.store(0, Ordering::SeqCst); 0 };
        spkui::eval(&format!("document.getElementById('n').textContent = {n}"));
    });
    spkui::run_html(
        r#"<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="spkui_emit('mas', {})">+1</button>
<button onclick="spkui_emit('reset', {})">Reset</button></body>"#,
        &spkui::Options { title: "Contador (spkui en Rust)".into(), width: 360, height: 260, ..Default::default() },
    )
}
