//! Android e iOS: huecos para las librerías de escritorio. No hacen nada todavía; más adelante irán al sistema (JNI / Objective-C).
#![allow(dead_code)]
pub mod rfd {
    use std::path::PathBuf;
    pub struct FileDialog;
    impl FileDialog {
        pub fn new() -> Self { FileDialog }
        pub fn set_title(self, _: &str) -> Self { self }
        pub fn set_file_name(self, _: &str) -> Self { self }
        pub fn add_filter<T: AsRef<str>>(self, _: &str, _: &[T]) -> Self { self }
        pub fn pick_file(self) -> Option<PathBuf> { None }
        pub fn save_file(self) -> Option<PathBuf> { None }
        pub fn pick_folder(self) -> Option<PathBuf> { None }
    }
}
pub mod arboard {
    pub struct Clipboard;
    impl Clipboard {
        pub fn new() -> Result<Self, ()> { Err(()) }
        pub fn set_text(&mut self, _: String) -> Result<(), ()> { Err(()) }
        pub fn get_text(&mut self) -> Result<String, ()> { Err(()) }
    }
}
pub mod notify_rust {
    pub struct Notification;
    impl Notification {
        pub fn new() -> Self { Notification }
        pub fn summary(&mut self, _: &str) -> &mut Self { self }
        pub fn body(&mut self, _: &str) -> &mut Self { self }
        pub fn show(&self) -> Result<(), ()> { Err(()) }
    }
}
pub mod muda {
    pub struct Menu;
    pub struct MenuId(pub String);
    pub struct MenuEvent { pub id: MenuId }
    impl MenuEvent {
        pub fn set_event_handler(_: Option<std::sync::Arc<dyn Fn(MenuEvent) + Send + Sync>>) {}
    }
}
