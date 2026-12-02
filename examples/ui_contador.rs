// cargo run --release --example ui_contador
use spkui::ui;
use std::sync::atomic::{AtomicI32, Ordering::SeqCst};
static N: AtomicI32 = AtomicI32::new(0);
fn main() {
    ui::window("Contador (spkui::ui)", 360, 260);
    ui::col(&[], || {
        ui::h1("Contador", &[]);
        ui::bind("n", "{}", &[]);
        ui::row(&[], || {
            ui::button("mas", "+1", &[]);
            ui::button("reset", "Reset", &[]);
        });
    });
    ui::state("n", 0);
    ui::on("mas", |_| { ui::set("n", N.fetch_add(1, SeqCst) + 1); });
    ui::on("reset", |_| { N.store(0, SeqCst); ui::set("n", 0); });
    ui::run().unwrap();
}
