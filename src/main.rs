#![windows_subsystem = "windows"]

mod config;
mod crosshair;
mod overlay;
mod renderer;

fn main() {
    unsafe { overlay::run() }
}
