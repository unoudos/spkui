//! En móvil no hay barra de menús: se queda la barra HTML de la página.
use crate::stubs::muda::Menu;
pub fn build(_: &serde_json::Value) -> Option<Menu> { None }
pub fn attach(_: &Menu, _: &tao::window::Window) -> bool { false }
