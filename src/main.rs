#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod devices;
#[cfg(windows)]
mod headset;
mod state;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
fn main() {
    windows::run();
}

#[cfg(all(not(windows), not(test)))]
compile_error!("hyperx-tray currently requires Windows");
