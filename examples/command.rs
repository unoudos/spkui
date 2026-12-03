//! Comando propio desde Rust: la página llama a `__spkui.invoke("suma", {a, b})` y recibe el resultado.
//! `cargo run --example command`
fn main() -> Result<(), spkui::Error> {
    spkui::command("suma", |a| {
        Ok(spkui::json!(a["a"].as_f64().unwrap_or(0.0) + a["b"].as_f64().unwrap_or(0.0)))
    });
    spkui::run_html(
        r#"<!doctype html><meta charset="utf-8">
<body style="font-family:sans-serif;padding:24px">
<h2>2 + 3 = <span id="r">…</span></h2>
<script>
(async () => {
  document.getElementById('r').textContent = await __spkui.invoke('suma', { a: 2, b: 3 });
})();
</script>"#,
        &spkui::Options { title: "command".into(), width: 360, height: 200, ..Default::default() },
    )
}
