#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod core;
pub mod devices;
mod protocols;
#[cfg(windows)]
mod transport;
#[cfg(windows)]
#[path = "platform/windows/mod.rs"]
mod windows;

#[cfg(windows)]
fn main() {
    windows::run();
}

#[cfg(all(not(windows), not(test)))]
compile_error!("headset-gauge currently requires Windows");
