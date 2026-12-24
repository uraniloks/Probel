#![cfg_attr(not(test), windows_subsystem = "windows")]
mod context;
mod monitor;
mod spelling;
mod startup;
#[cfg(test)]
mod tests;
mod update;
const VERSION: &str = env!("CARGO_PKG_VERSION");
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn folder() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Probel")
}
mod tray;
fn main() {
    tray::main()
}
