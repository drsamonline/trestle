//! Pure Win32 Subsystem 2 GUI for trim (Windows 10 Style with Menus, Telemetry Dashboard & Memory Controls)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_USER_PROCS: HWND = 0;
static mut CHK_STANDBY: HWND = 0;
static mut CHK_CACHE: HWND = 0;
static mut COMBO_PROFILE: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_TELEMETRY: usize = 101;
const ID_BTN_TRIM_WS: usize = 102;
const ID_BTN_PURGE_STANDBY: usize = 103;
const ID_BTN_FLUSH_CACHE: usize = 104;
const ID_BTN_EXEC_PROFILE: usize = 105;
const ID_BTN_CLEAR: usize = 106;

const ID_CHK_USER_PROCS: usize = 201;
const ID_CHK_STANDBY: usize = 202;
const ID_CHK_CACHE: usize = 203;

const ID_MENU_TRIM: usize = 301;
const ID_MENU_STANDBY: usize = 302;
const ID_MENU_FLUSH: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("TRIM_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Trim_Modern_WindowClass");
        let title = to_wide("Trim - RAM Working Set Optimizer & Cache Purger");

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
            "Trim Memory Optimizer",
            &[
                ("Trim All Working Sets\tCtrl+T", ID_MENU_TRIM),
                ("Purge Standby Memory\tCtrl+P", ID_MENU_STANDBY),
                ("Flush System File Cache\tCtrl+F", ID_MENU_FLUSH),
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
        ID_BTN_TRIM_WS => ButtonKind::Success,
        ID_BTN_PURGE_STANDBY => ButtonKind::Primary,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Real-Time Memory Telemetry Summary Cards
            create_groupbox(hwnd, " Real-Time Physical Memory Metrics & Telemetry ", 16, 70, 812, 100, theme.font_semibold);

            let m = core::get_memory_telemetry();
            let card_total = format!("Total RAM\n{} MB", m.total_ram_mb);
            let card_used = format!("Used RAM ({}%)\n{} MB", m.memory_load_percent, m.used_ram_mb);
            let card_avail = format!("Available Free\n{} MB", m.available_ram_mb);
            let card_standby = format!("Standby Cache\n{} MB", m.standby_list_mb);

            create_label(hwnd, &card_total, 32, 94, 180, 40, theme.font_semibold);
            create_label(hwnd, &card_used, 230, 94, 180, 40, theme.font_semibold);
            create_label(hwnd, &card_avail, 430, 94, 180, 40, theme.font_semibold);
            create_label(hwnd, &card_standby, 630, 94, 180, 40, theme.font_semibold);

            create_win10_button(hwnd, "Refresh Telemetry", ID_BTN_TELEMETRY, 32, 136, 150, 24);
            create_win10_button(hwnd, "Trim Working Sets", ID_BTN_TRIM_WS, 192, 136, 160, 24);
            create_win10_button(hwnd, "Purge Standby List", ID_BTN_PURGE_STANDBY, 362, 136, 160, 24);
            create_win10_button(hwnd, "Flush File Cache", ID_BTN_FLUSH_CACHE, 532, 136, 150, 24);

            // GroupBox 2: Practical Optimization Scope & Profile Settings
            create_groupbox(hwnd, " Selective Optimization Scope & Automation Profiles ", 16, 178, 812, 70, theme.font_semibold);
            CHK_USER_PROCS = create_checkbox(hwnd, "Trim Desktop User Working Sets", ID_CHK_USER_PROCS, 32, 204, 230, 24, true, theme.font_regular);
            CHK_STANDBY = create_checkbox(hwnd, "Flush Standby Page List", ID_CHK_STANDBY, 270, 204, 180, 24, true, theme.font_regular);
            CHK_CACHE = create_checkbox(hwnd, "Flush File Cache", ID_CHK_CACHE, 460, 204, 130, 24, true, theme.font_regular);

            let profiles = [
                "Balanced (Working Sets Only)",
                "Aggressive (Working Sets + Standby)",
                "Gaming Mode (Maximum Free Memory)",
            ];
            COMBO_PROFILE = create_combobox(hwnd, &profiles, 401, 595, 202, 165, 120, theme.font_regular);
            create_win10_button(hwnd, "Apply Profile", ID_BTN_EXEC_PROFILE, 765, 201, 55, 26);

            // Terminal Log Console
            create_label(hwnd, "Memory Reclaim Stream & Kernel Telemetry Log:", 16, 256, 320, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 278, 812, 358, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, &format!("Total RAM: {} MB | In Use: {} MB ({}%) | Available: {} MB", m.total_ram_mb, m.used_ram_mb, m.memory_load_percent, m.available_ram_mb), theme.font_regular);

            append_log(EDIT_LOG, "[*] Trim RAM Working Set Optimizer & Cache Purger ready.\r\n");
            append_log(EDIT_LOG, &format!("[*] Initial load: {}% ({} MB used / {} MB total).\r\n", m.memory_load_percent, m.used_ram_mb, m.total_ram_mb));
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
                "TRIM",
                "RAM Working Set Optimizer & System Memory Cache Purger",
                "MEMORY & CACHE",
                rgb(0, 150, 136),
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
                ID_BTN_TELEMETRY | IDM_VIEW_REFRESH => {
                    let m = core::get_memory_telemetry();
                    append_log(EDIT_LOG, "=== REAL-TIME RAM TELEMETRY ===\r\n");
                    append_log(EDIT_LOG, &format!("Total Physical Memory: {:>6} MB\r\n", m.total_ram_mb));
                    append_log(EDIT_LOG, &format!("Used Physical Memory:  {:>6} MB ({}% Load)\r\n", m.used_ram_mb, m.memory_load_percent));
                    append_log(EDIT_LOG, &format!("Available Free Memory: {:>6} MB\r\n", m.available_ram_mb));
                    append_log(EDIT_LOG, &format!("Standby Page List:     {:>6} MB\r\n", m.standby_list_mb));
                    append_log(EDIT_LOG, &format!("Modified Page List:    {:>6} MB\r\n", m.modified_list_mb));
                    append_log(EDIT_LOG, "===============================\r\n");
                    set_statusbar_text(STATUSBAR, &format!("Load: {}% | Available: {} MB | Standby: {} MB", m.memory_load_percent, m.available_ram_mb, m.standby_list_mb));
                }
                ID_BTN_TRIM_WS | ID_MENU_TRIM => {
                    append_log(EDIT_LOG, "[*] Executing EmptyWorkingSet across active process snapshot...\r\n");
                    match core::purge_working_set() {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            let m = core::get_memory_telemetry();
                            set_statusbar_text(STATUSBAR, &format!("Trimmed working sets | Available RAM: {} MB", m.available_ram_mb));
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_PURGE_STANDBY | ID_MENU_STANDBY => {
                    append_log(EDIT_LOG, "[*] Flushing Windows standby memory page list...\r\n");
                    match core::purge_standby_list() {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            let m = core::get_memory_telemetry();
                            set_statusbar_text(STATUSBAR, &format!("Standby purged | Available RAM: {} MB", m.available_ram_mb));
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_FLUSH_CACHE | ID_MENU_FLUSH => {
                    append_log(EDIT_LOG, "[*] Flushing the modified page list to disk...\r\n");
                    match core::purge_system_file_cache() {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            set_statusbar_text(STATUSBAR, "Modified pages flushed");
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_EXEC_PROFILE => {
                    let profile = get_combobox_text(COMBO_PROFILE);
                    append_log(EDIT_LOG, &format!("[*] Executing memory profile: {}\r\n", profile));
                    // These used to be `.map(|msg| log(msg))`, which dropped the
                    // Err on the floor: a failing profile step logged nothing at
                    // all and the summary line still said "complete". Report it.
                    match core::purge_working_set() {
                        Ok(msg) => append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg)),
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Working-set trim failed: {}\r\n", e)),
                    }
                    if profile.contains("Aggressive") || profile.contains("Gaming") {
                        match core::purge_standby_list() {
                            Ok(msg) => append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg)),
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Standby purge failed: {}\r\n", e)),
                        }
                    }
                    if profile.contains("Gaming") {
                        match core::purge_system_file_cache() {
                            Ok(msg) => append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg)),
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Modified-page flush failed: {}\r\n", e)),
                        }
                    }
                    let m = core::get_memory_telemetry();
                    append_log(EDIT_LOG, &format!("[*] Profile steps finished. Available RAM now: {} MB ({}% Load)\r\n", m.available_ram_mb, m.memory_load_percent));
                    set_statusbar_text(STATUSBAR, &format!("Profile applied | Available RAM: {} MB ({}%)", m.available_ram_mb, m.memory_load_percent));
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
                        "Trim",
                        "1.0.0",
                        "RAM Working Set Optimizer & Cache Purger. Enumerate processes, flush standby page lists, and reclaim unmapped working sets.",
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
