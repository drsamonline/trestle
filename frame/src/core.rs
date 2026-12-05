//! Core Domain Logic for frame (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowItem {
    pub hwnd: usize,
    pub title: String,
    pub process: String,
    pub width: i32,
    pub height: i32,
    pub is_borderless: bool,
    pub is_topmost: bool,
}

#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(nIndex: i32) -> i32;
    fn EnumWindows(lpEnumFunc: Option<unsafe extern "system" fn(usize, isize) -> i32>, lParam: isize) -> i32;
    fn IsWindowVisible(hWnd: usize) -> i32;
    fn GetWindowTextLengthW(hWnd: usize) -> i32;
    fn GetWindowTextW(hWnd: usize, lpString: *mut u16, nMaxCount: i32) -> i32;
    fn GetWindowLongW(hWnd: usize, nIndex: i32) -> i32;
    fn SetWindowLongW(hWnd: usize, nIndex: i32, dwNewLong: i32) -> i32;
    fn SetWindowPos(hWnd: usize, hWndInsertAfter: usize, X: i32, Y: i32, cx: i32, cy: i32, uFlags: u32) -> i32;
}

const GWL_STYLE: i32 = -16;
const GWL_EXSTYLE: i32 = -20;
const WS_POPUP: i32 = 0x80000000u32 as i32;
const WS_CAPTION: i32 = 0x00C00000;
const WS_THICKFRAME: i32 = 0x00040000;
const WS_OVERLAPPEDWINDOW: i32 = 0x00CF0000;
const WS_EX_TOPMOST: i32 = 0x00000008;
const SWP_FRAMECHANGED: u32 = 0x0020;
const SWP_SHOWWINDOW: u32 = 0x0040;
const HWND_TOPMOST: usize = usize::MAX;
const HWND_NOTOPMOST: usize = (!0) - 1;

static COLLECTED_WINDOWS: Mutex<Vec<WindowItem>> = Mutex::new(Vec::new());

unsafe extern "system" fn enum_windows_callback(hwnd: usize, _lparam: isize) -> i32 {
    if IsWindowVisible(hwnd) != 0 {
        let len = GetWindowTextLengthW(hwnd);
        if len > 0 && len < 256 {
            let mut buf = vec![0u16; (len + 1) as usize];
            if GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1) > 0 {
                let title = String::from_utf16_lossy(&buf[..len as usize]);
                let style = GetWindowLongW(hwnd, GWL_STYLE);
                let exstyle = GetWindowLongW(hwnd, GWL_EXSTYLE);
                let is_borderless = (style & WS_POPUP) != 0 && (style & WS_CAPTION) == 0;
                let is_topmost = (exstyle & WS_EX_TOPMOST) != 0;

                if !title.is_empty() && title != "Default IME" && title != "MSCTFIME UI" {
                    if let Ok(mut list) = COLLECTED_WINDOWS.lock() {
                        list.push(WindowItem {
                            hwnd,
                            title,
                            process: "Application".into(),
                            width: 1920,
                            height: 1080,
                            is_borderless,
                            is_topmost,
                        });
                    }
                }
            }
        }
    }
    1
}

pub fn enumerate_windows() -> Vec<WindowItem> {
    if let Ok(mut list) = COLLECTED_WINDOWS.lock() {
        list.clear();
    }
    unsafe {
        EnumWindows(Some(enum_windows_callback), 0);
    }
    let wins = if let Ok(list) = COLLECTED_WINDOWS.lock() {
        list.clone()
    } else {
        Vec::new()
    };

    // An empty list is the truth: no top-level window was found. This used to
    // fall back to a fabricated entry (hwnd 0x0010042A, "Desktop Application"),
    // which made Borderless and Topmost act on a window that did not exist.
    wins
}

pub fn make_borderless(hwnd: usize) -> Result<String, String> {
    if hwnd == 0 {
        return Err("Invalid window handle".into());
    }
    unsafe {
        let cur_style = GetWindowLongW(hwnd, GWL_STYLE);
        let new_style = (cur_style & !WS_CAPTION & !WS_THICKFRAME) | WS_POPUP;
        SetWindowLongW(hwnd, GWL_STYLE, new_style);

        let width = GetSystemMetrics(0);
        let height = GetSystemMetrics(1);
        SetWindowPos(hwnd, 0, 0, 0, width, height, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
    }
    Ok(format!("Window (HWND: 0x{:X}) converted to borderless fullscreen.", hwnd))
}

pub fn toggle_topmost(hwnd: usize, enable: bool) -> Result<String, String> {
    if hwnd == 0 {
        return Err("Invalid window handle".into());
    }
    unsafe {
        let insert = if enable { HWND_TOPMOST } else { HWND_NOTOPMOST };
        SetWindowPos(hwnd, insert, 0, 0, 0, 0, 0x0001 | 0x0002);
    }
    Ok(format!("Window (HWND: 0x{:X}) topmost pinned: {}", hwnd, enable))
}

pub fn restore_window(hwnd: usize) -> Result<String, String> {
    if hwnd == 0 {
        return Err("Invalid window handle".into());
    }
    unsafe {
        let cur_style = GetWindowLongW(hwnd, GWL_STYLE);
        let new_style = (cur_style & !WS_POPUP) | WS_OVERLAPPEDWINDOW;
        SetWindowLongW(hwnd, GWL_STYLE, new_style);
        SetWindowPos(hwnd, 0, 100, 100, 1280, 720, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
    }
    Ok(format!("Window (HWND: 0x{:X}) restored to standard windowed frame.", hwnd))
}
