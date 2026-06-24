# Crosshair Overlay

Lightweight always-on-top click-through crosshair overlay for Windows. Rust.

## Commands
cargo build / cargo run / cargo build --release

## Stack
- Win32 layered window via `windows-sys` — not softbuffer/winit for rendering
- `tiny-skia` for drawing into BGRA pixmap
- `eframe`/`egui` for settings window (dedicated thread)
- `tray-icon` on main thread (Windows requirement)
- Config: serde + toml, stored at %APPDATA%\crosshair\config.toml

## Rules
- tray-icon must stay on the main thread
- UpdateLayeredWindow needs premultiplied alpha — tiny-skia output is straight RGBA, swap R/B and premultiply on copy
- Never mix SetLayeredWindowAttributes and UpdateLayeredWindow on the same window
- biHeight in BITMAPINFOHEADER must be negative (top-down DIB)
- Only re-render on config change, not every frame — idle CPU target <0.1%
- eframe blocks its thread — always spawn on a dedicated thread