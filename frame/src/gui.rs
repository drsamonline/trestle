//! Pure Win32 Subsystem 2 GUI for frame (Windows 10 Style with Menus, Window ListView & Z-Order Controls)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_TARGET_HWND: HWND = 0;
static mut EDIT_TARGET_TITLE: HWND = 0;
static mut LV_WINDOWS: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_STRIP_BORDER: HWND = 0;
static mut CHK_TOPMOST_AUTO: HWND = 0;
static mut MAIN_HWND: HWND = 0;
static IS_TOPMOST_ACTIVE: AtomicBool = AtomicBool::new(false);

const ID_BTN_REFRESH_WINS: usize = 101;
const ID_BTN_MAKE_BORDERLESS: usize = 102;
const ID_BTN_TOGGLE_TOPMOST: usize = 103;
const ID_BTN_RESTORE_FRAME: usize = 104;
const ID_BTN_CLEAR: usize = 105;

const ID_CHK_STRIP_BORDER: usize = 201;
const ID_CHK_TOPMOST_AUTO: usize = 202;

const ID_MENU_BORDERLESS: usize = 301;
const ID_MENU_RESTORE: usize = 302;
const ID_MENU_TOPMOST: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("FRAME_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Frame_Modern_WindowClass");
        let title = to_wide("Frame - Borderless Window Manager & Gaming Frame");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0x0003,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: 0,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: theme.bg_brush,
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: 0,
        };

        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            scale(80), scale(80), scale(860), scale(720),
            0, 0, 0, null_mut(),
        );

        if hwnd == 0 { return; }
        MAIN_HWND = hwnd;

        create_standard_app_menu(
            hwnd,
            "Frame Window Manager",
            &[
                ("Make Borderless Fullscreen\tCtrl+B", ID_MENU_BORDERLESS),
                ("Restore Window Frame\tCtrl+R", ID_MENU_RESTORE),
                ("Toggle Always-On-Top\tCtrl+T", ID_MENU_TOPMOST),
            ],
        );

        if test_mode {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }

        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);

        // Routes every message through IsDialogMessageW first, so Tab and the
        // arrow keys move between controls instead of doing nothing.
        run_message_loop(hwnd);
    }
}

fn get_button_kind(id: usize) -> ButtonKind {
    match id {
        ID_BTN_MAKE_BORDERLESS => ButtonKind::Primary,
        ID_BTN_TOGGLE_TOPMOST => ButtonKind::Success,
        ID_BTN_RESTORE_FRAME => ButtonKind::Danger,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Target Window Selection
            create_groupbox(hwnd, " Target Application Selection (Select from List Below) ", 16, 70, 812, 64, theme.font_semibold);
            create_label(hwnd, "Target HWND:", 32, 98, 85, 20, theme.font_regular);
            EDIT_TARGET_HWND = create_edit(hwnd, "", 401, 120, 96, 130, 24, theme.font_regular);

            create_label(hwnd, "Window Title:", 265, 98, 85, 20, theme.font_regular);
            EDIT_TARGET_TITLE = create_edit(hwnd, "", 402, 355, 96, 365, 24, theme.font_regular);
            create_win10_button(hwnd, "Refresh", ID_BTN_REFRESH_WINS, 728, 95, 85, 26);

            // Multi-Column ListView for Visible Windows
            create_label(hwnd, "Active Visible Desktop Windows:", 16, 142, 280, 20, theme.font_semibold);
            LV_WINDOWS = create_listview(hwnd, 501, 16, 164, 812, 210, theme.font_regular);
            add_listview_column(LV_WINDOWS, 0, "#", 40);
            add_listview_column(LV_WINDOWS, 1, "HWND", 110);
            add_listview_column(LV_WINDOWS, 2, "Window Caption / Title", 330);
            add_listview_column(LV_WINDOWS, 3, "Resolution", 110);
            add_listview_column(LV_WINDOWS, 4, "Borderless", 85);
            add_listview_column(LV_WINDOWS, 5, "Topmost", 80);

            // GroupBox 2: Window Geometry & Frame Options
            create_groupbox(hwnd, " Transformation Controls & Options ", 16, 382, 812, 64, theme.font_semibold);
            CHK_STRIP_BORDER = create_checkbox(hwnd, "Remove Caption & Thickframe Borders (WS_POPUP)", ID_CHK_STRIP_BORDER, 32, 408, 300, 24, true, theme.font_regular);
            CHK_TOPMOST_AUTO = create_checkbox(hwnd, "Maintain Always-On-Top (HWND_TOPMOST)", ID_CHK_TOPMOST_AUTO, 340, 408, 260, 24, false, theme.font_regular);

            create_win10_button(hwnd, "Borderless", ID_BTN_MAKE_BORDERLESS, 608, 405, 95, 26);
            create_win10_button(hwnd, "Restore", ID_BTN_RESTORE_FRAME, 710, 405, 102, 26);

            // Log Console
            create_label(hwnd, "Window Geometry & Z-Order Telemetry Stream:", 16, 454, 300, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 476, 812, 160, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Click on any window row in the list above to target it", theme.font_regular);

            populate_windows(hwnd);
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            let width = rc.right - rc.left;

            paint_header(
                hdc,
                width,
                "FRAME",
                "Borderless Fullscreen Window Manager & Gaming Display Frame",
                "WINDOW MANAGEMENT",
                rgb(102, 102, 204),
                theme,
            );

            EndPaint(hwnd, &ps);
            0
        }

        WM_DRAWITEM => {
            let dis = &*(lparam as *const DRAWITEMSTRUCT);
            if dis.CtlType == ODT_BUTTON {
                let kind = get_button_kind(dis.CtlID as usize);
                draw_win10_button(dis, kind, theme.font_semibold);
                return 1;
            }
            0
        }

        WM_NOTIFY => {
            let sel = get_listview_selected(LV_WINDOWS);
            if let Some(row) = sel {
                let hwnd_str = get_listview_text(LV_WINDOWS, row, 1);
                let title = get_listview_text(LV_WINDOWS, row, 2);
                if !hwnd_str.is_empty() {
                    set_text(EDIT_TARGET_HWND, &hwnd_str);
                    set_text(EDIT_TARGET_TITLE, &title);
                }
            }
            0
        }

        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let edit_hdc = wparam as HDC;
            let ctl_hwnd = lparam as HWND;
            if ctl_hwnd == EDIT_LOG {
                SetTextColor(edit_hdc, rgb(0, 255, 128));
                SetBkColor(edit_hdc, rgb(30, 30, 30));
                return theme.log_bg_brush as LRESULT;
            }
            SetBkMode(edit_hdc, 1);
            theme.bg_brush as LRESULT
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            match id {
                ID_BTN_REFRESH_WINS | IDM_VIEW_REFRESH => {
                    populate_windows(hwnd);
                }
                ID_BTN_MAKE_BORDERLESS | ID_MENU_BORDERLESS => {
                    let text = get_text(EDIT_TARGET_HWND);
                    let clean = text.trim().trim_start_matches("0x").trim_start_matches("0X");
                    if let Ok(h) = usize::from_str_radix(clean, 16) {
                        append_log(EDIT_LOG, &format!("[*] Transforming window 0x{:X} into borderless fullscreen...\r\n", h));
                        match core::make_borderless(h) {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, &format!("Window 0x{:X} set to borderless fullscreen", h));
                                populate_windows(hwnd);
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Operation failed");
                            }
                        }
                    } else {
                        append_log(EDIT_LOG, "[!] Please select a valid window row or enter a hexadecimal HWND.\r\n");
                    }
                }
                ID_BTN_TOGGLE_TOPMOST | ID_MENU_TOPMOST => {
                    let text = get_text(EDIT_TARGET_HWND);
                    let clean = text.trim().trim_start_matches("0x").trim_start_matches("0X");
                    if let Ok(h) = usize::from_str_radix(clean, 16) {
                        let active = !IS_TOPMOST_ACTIVE.load(Ordering::SeqCst);
                        IS_TOPMOST_ACTIVE.store(active, Ordering::SeqCst);
                        append_log(EDIT_LOG, &format!("[*] Toggling topmost state for 0x{:X} to {}...\r\n", h, active));
                        match core::toggle_topmost(h, active) {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, &format!("Window 0x{:X} topmost set to {}", h, active));
                                populate_windows(hwnd);
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                        }
                    } else {
                        append_log(EDIT_LOG, "[!] Invalid HWND format.\r\n");
                    }
                }
                ID_BTN_RESTORE_FRAME | ID_MENU_RESTORE => {
                    let text = get_text(EDIT_TARGET_HWND);
                    let clean = text.trim().trim_start_matches("0x").trim_start_matches("0X");
                    if let Ok(h) = usize::from_str_radix(clean, 16) {
                        append_log(EDIT_LOG, &format!("[*] Restoring standard window frame for 0x{:X}...\r\n", h));
                        match core::restore_window(h) {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, &format!("Window 0x{:X} restored", h));
                                populate_windows(hwnd);
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                        }
                    } else {
                        append_log(EDIT_LOG, "[!] Invalid HWND format.\r\n");
                    }
                }
                IDM_EDIT_CLEAR | ID_BTN_CLEAR => {
                    set_text(EDIT_LOG, "");
                }
                IDM_FILE_EXIT => {
                    unsafe { PostQuitMessage(0); }
                }
                IDM_HELP_ABOUT => {
                    show_about_dialog(
                        hwnd,
                        "Frame",
                        "1.0.0",
                        "Borderless Fullscreen Window Manager & Display Frame. Enumerate visible desktop windows, convert window styles, and manage z-order topmost pinning.",
                    );
                }
                _ => {}
            }
            0
        }

        WM_CLOSE => {
            unsafe { PostQuitMessage(0); }
            0
        }

        WM_DESTROY => {
            unsafe { PostQuitMessage(0); }
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn populate_windows(_hwnd: HWND) {
    clear_listview(LV_WINDOWS);
    let wins = core::enumerate_windows();
    append_log(EDIT_LOG, &format!("[*] Discovered {} top-level windows.\r\n", wins.len()));
    for (idx, w) in wins.iter().enumerate() {
        let row = add_listview_row(LV_WINDOWS, idx as i32, &format!("{}", idx + 1));
        set_listview_subitem(LV_WINDOWS, row, 1, &format!("0x{:08X}", w.hwnd));
        set_listview_subitem(LV_WINDOWS, row, 2, &w.title);
        set_listview_subitem(LV_WINDOWS, row, 3, &format!("{}x{}", w.width, w.height));
        set_listview_subitem(LV_WINDOWS, row, 4, if w.is_borderless { "YES" } else { "NO" });
        set_listview_subitem(LV_WINDOWS, row, 5, if w.is_topmost { "PINNED" } else { "NORMAL" });
    }
    if let Some(first) = wins.first() {
        set_text(EDIT_TARGET_HWND, &format!("0x{:08X}", first.hwnd));
        set_text(EDIT_TARGET_TITLE, &first.title);
    }
    set_statusbar_text(STATUSBAR, &format!("Total Running Windows: {} | Ready", wins.len()));
}
