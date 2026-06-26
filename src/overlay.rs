use std::ptr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, TrayIconBuilder,
};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_NCRENDERING_POLICY, DWMNCRP_DISABLED};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetSystemMetrics, IDC_ARROW,
    LoadCursorW, MSG, PostMessageW, PostQuitMessage, RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN,
    SW_SHOW, ShowWindow, TranslateMessage, WNDCLASSEXW, WM_APP, WM_DESTROY, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::config::{Config, config_path};

// WM_APP + 1: config file changed, re-render
const WM_CONFIG_CHANGED: u32 = WM_APP + 1;

pub unsafe fn run() {
    unsafe {
        let width = GetSystemMetrics(SM_CXSCREEN);
        let height = GetSystemMetrics(SM_CYSCREEN);

        let hinstance = GetModuleHandleW(ptr::null());
        let class_name: Vec<u16> = "CrosshairOverlay\0".encode_utf16().collect();

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: 0,
            hCursor: LoadCursorW(0, IDC_ARROW),
            hbrBackground: 0,
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            ptr::null(),
            WS_POPUP,
            0,
            0,
            width,
            height,
            0,
            0,
            hinstance,
            ptr::null(),
        );

        let policy = DWMNCRP_DISABLED;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY as u32,
            &policy as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        let cfg = Arc::new(Mutex::new(Config::load()));
        {
            let cfg = cfg.lock().unwrap();
            crate::renderer::render(hwnd, width, height, &cfg);
        }
        ShowWindow(hwnd, SW_SHOW);

        // Hot-reload watcher thread
        {
            let cfg = Arc::clone(&cfg);
            std::thread::spawn(move || {
                let path = config_path();
                let mut last_modified = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);

                loop {
                    std::thread::sleep(Duration::from_millis(500));
                    let modified = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .unwrap_or(SystemTime::UNIX_EPOCH);
                    if modified != last_modified {
                        last_modified = modified;
                        if let Ok(new_cfg) = std::fs::read_to_string(&path)
                            .ok()
                            .and_then(|s| toml::from_str::<Config>(&s).ok())
                            .ok_or(())
                        {
                            *cfg.lock().unwrap() = new_cfg;
                            PostMessageW(hwnd, WM_CONFIG_CHANGED, 0, 0);
                        }
                    }
                }
            });
        }

        let config_item = MenuItem::new("Config", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        let menu = Menu::new();
        menu.append(&config_item).unwrap();
        menu.append(&quit_item).unwrap();
        let icon = Icon::from_rgba(make_icon_rgba(), 16, 16).unwrap();
        let _tray = TrayIconBuilder::new()
            .with_tooltip("Crosshair")
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .build()
            .unwrap();

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);

            if msg.message == WM_CONFIG_CHANGED {
                let cfg = cfg.lock().unwrap();
                crate::renderer::render(hwnd, width, height, &cfg);
            }

            if let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == config_item.id() {
                    let path = crate::config::config_path();
                    let _ = std::process::Command::new("notepad").arg(&path).spawn();
                } else if event.id == quit_item.id() {
                    PostQuitMessage(0);
                }
            }
        }
    }
}

fn make_icon_rgba() -> Vec<u8> {
    const S: usize = 16;
    let mut rgba = vec![0u8; S * S * 4];
    let green = [0u8, 255, 0, 255];
    for i in 0..S {
        for row in [7usize, 8] {
            let idx = (row * S + i) * 4;
            rgba[idx..idx + 4].copy_from_slice(&green);
        }
        for col in [7usize, 8] {
            let idx = (i * S + col) * 4;
            rgba[idx..idx + 4].copy_from_slice(&green);
        }
    }
    rgba
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
