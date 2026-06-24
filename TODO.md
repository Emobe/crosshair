# Todo

## Config
Wire up the TOML struct and load/save. Replace hardcoded crosshair values (color, thickness, arm length, gap) with config-driven ones. Store at `%APPDATA%\crosshair\config.toml`, create with defaults on first run.

## Settings UI
egui window (dedicated thread, eframe blocks) that reads the current config and writes changes back. Triggers a re-render of the overlay on each change. Opened from tray icon menu.

## Tray Icon
System tray icon with right-click menu: Show/Hide overlay, Open Settings, Quit. Must stay on the main thread (Windows requirement).

## Hotkeys
Global hotkey to toggle overlay visibility. Registered with `RegisterHotKey` on the main thread. Consider making the key configurable via settings.

## Multi-monitor
Detect all monitors, create one overlay window per monitor, each sized and positioned to its bounds. Leave last — additive and doesn't break anything already built.
