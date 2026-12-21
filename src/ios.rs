//! Entrada de spkui en iOS (experimento): el `main` de la app llama a spkui_ios_main; tao arranca UIApplication.
use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoop, EventLoopWindowTarget};

/// iOS no puede volver del bucle de eventos (tao no tiene run_return): `run` no retorna nunca.
pub trait RunReturnIos<T: 'static> {
    fn run_return<F>(self, f: F)
    where F: FnMut(Event<'_, T>, &EventLoopWindowTarget<T>, &mut ControlFlow) + 'static;
}

impl<T: 'static> RunReturnIos<T> for EventLoop<T> {
    fn run_return<F>(self, f: F)
    where F: FnMut(Event<'_, T>, &EventLoopWindowTarget<T>, &mut ControlFlow) + 'static {
        self.run(f)
    }
}

#[no_mangle]
pub extern "C" fn spkui_ios_main() {
    if let Err(e) = crate::api::run_html(include_str!("movil.html"), &Default::default()) {
        eprintln!("[spkui] {e}");
    }
}
