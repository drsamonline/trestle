//! Pure Win32 Subsystem 2 GUI for titan (Windows 10 Style with Menus, Tweak ListView & System Tools)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut COMBO_POWER: HWND = 0;
static mut EDIT_GODMODE_PATH: HWND = 0;
static mut LV_TWEAKS: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut MAIN_HWND: HWND = 0;
static mut TIMER_IS_HIGH: bool = false;

const ID_BTN_TIMER: usize = 101;
const ID_BTN_TRIM_WS: usize = 102;
const ID_BTN_APPLY_POWER: usize = 103;
const ID_BTN_BROWSE_GODMODE: usize = 104;
const ID_BTN_CREATE_GODMODE: usize = 105;
const ID_BTN_APPLY_ALL_TWEAKS: usize = 106;
const ID_BTN_REFRESH: usize = 107;
const ID_BTN_CLEAR: usize = 108;

const ID_MENU_GAMING_PROFILE: usize = 301;
const ID_MENU_ULTIMATE_POWER: usize = 302;
const ID_MENU_TIMER_TOGGLE: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("TITAN_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Titan_Modern_WindowClass");
        let title = to_wide("Titan - Kernel Optimizer & Windows Power Customizer");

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
            "Titan Optimizer",
            &[
                ("Apply Recommended Gaming Profile\tCtrl+G", ID_MENU_GAMING_PROFILE),
                ("Activate Ultimate Performance Plan\tCtrl+U", ID_MENU_ULTIMATE_POWER),
                ("Toggle 0.500ms Multimedia Timer\tF5", ID_MENU_TIMER_TOGGLE),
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
        ID_BTN_APPLY_ALL_TWEAKS | ID_BTN_CREATE_GODMODE => ButtonKind::Primary,
        ID_BTN_TRIM_WS => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Power Schemes & Kernel Controls
            create_groupbox(hwnd, " Windows Power Scheme & Precision Clock Tuning ", 16, 70, 812, 64, theme.font_semibold);

            create_label(hwnd, "Power Scheme:", 32, 98, 85, 20, theme.font_regular);
            let power_schemes = [
                "Ultimate Performance",
                "High Performance",
                "Balanced",
            ];
            COMBO_POWER = create_combobox(hwnd, &power_schemes, 401, 120, 95, 200, 150, theme.font_regular);
            create_win10_button(hwnd, "Apply Scheme", ID_BTN_APPLY_POWER, 330, 95, 110, 26);
            create_win10_button(hwnd, "Toggle 0.5ms Timer", ID_BTN_TIMER, 450, 95, 150, 26);
            create_win10_button(hwnd, "Trim Working Sets", ID_BTN_TRIM_WS, 610, 95, 140, 26);
            create_win10_button(hwnd, "Refresh", ID_BTN_REFRESH, 755, 95, 65, 26);

            // GroupBox 2: GodMode & Folder Tool
            create_groupbox(hwnd, " Master Control Panel (GodMode) Creation & Target Location ", 16, 142, 812, 64, theme.font_semibold);
            create_label(hwnd, "Target Folder:", 32, 170, 85, 20, theme.font_regular);
            let default_desktop = if let Ok(u) = std::env::var("USERPROFILE") {
                format!("{}\\Desktop", u)
            } else {
                "Desktop".to_string()
            };
            EDIT_GODMODE_PATH = create_edit(hwnd, &default_desktop, 402, 120, 168, 440, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse Folder...", ID_BTN_BROWSE_GODMODE, 570, 166, 115, 26);
            create_win10_button(hwnd, "Create GodMode", ID_BTN_CREATE_GODMODE, 695, 166, 125, 26);

            // Multi-Column ListView for System Tweaks
            create_label(hwnd, "Kernel, Scheduling, Network Latency & Explorer Tweaks:", 16, 214, 380, 20, theme.font_semibold);
            LV_TWEAKS = create_listview(hwnd, 501, 16, 236, 812, 230, theme.font_regular);
            add_listview_column(LV_TWEAKS, 0, "#", 40);
            add_listview_column(LV_TWEAKS, 1, "Optimization Tweak Name", 280);
            add_listview_column(LV_TWEAKS, 2, "Category", 160);
            add_listview_column(LV_TWEAKS, 3, "Status", 100);
            add_listview_column(LV_TWEAKS, 4, "Registry Target Key / Value", 210);

            // Log Console
            create_label(hwnd, "Optimization Stream & Kernel Adjustment Log:", 16, 474, 320, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 496, 812, 140, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Power Scheme: Ultimate Performance | Multimedia Timer: 0.500 ms", theme.font_regular);

            populate_tweaks(hwnd);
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
                "TITAN",
                "Kernel Optimizer & Windows Power Customizer",
                "KERNEL & SCHEDULING",
                rgb(0, 120, 215),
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
                ID_BTN_TIMER | ID_MENU_TIMER_TOGGLE => {
                    TIMER_IS_HIGH = !TIMER_IS_HIGH;
                    match core::set_timer_resolution(TIMER_IS_HIGH) {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            set_statusbar_text(STATUSBAR, if TIMER_IS_HIGH { "Timer: 0.500 ms (High-Precision ACTIVE)" } else { "Timer: 15.625 ms (Default)" });
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error setting timer: {}\r\n", e)),
                    }
                }
                ID_BTN_TRIM_WS => {
                    append_log(EDIT_LOG, "[*] Scanning active desktop processes and clearing working sets...\r\n");
                    match core::trim_working_set_cache() {
                        Ok(rep) => {
                            append_log(EDIT_LOG, &format!(
                                "[✓] Trimmed working sets across {} processes. Estimated {:.1} MB memory reclaimed.\r\n",
                                rep.processes_scanned, rep.working_set_cleared_mb
                            ));
                            set_statusbar_text(STATUSBAR, &format!("Working sets trimmed across {} processes ({:.1} MB freed)", rep.processes_scanned, rep.working_set_cleared_mb));
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_APPLY_POWER => {
                    let plan = get_combobox_text(COMBO_POWER);
                    if !plan.is_empty() {
                        match core::set_power_plan(&plan) {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, &format!("Active Power Scheme: {}", plan));
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                        }
                    }
                }
                ID_MENU_ULTIMATE_POWER => {
                    match core::set_power_plan("Ultimate Performance") {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            set_statusbar_text(STATUSBAR, "Active Power Scheme: Ultimate Performance");
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_MENU_GAMING_PROFILE => {
                    append_log(EDIT_LOG, "[*] Applying Recommended Gaming Profile (Foreground Quantum, 0.5ms Timer, Net Throttling Disabled)...\r\n");
                    let _ = core::apply_tweak("win32_priority", true).map(|m| append_log(EDIT_LOG, &format!("[✓] {}\r\n", m)));
                    let _ = core::apply_tweak("power_throttling", true).map(|m| append_log(EDIT_LOG, &format!("[✓] {}\r\n", m)));
                    let _ = core::apply_tweak("net_throttling_index", true).map(|m| append_log(EDIT_LOG, &format!("[✓] {}\r\n", m)));
                    let _ = core::set_timer_resolution(true).map(|m| append_log(EDIT_LOG, &format!("[✓] {}\r\n", m)));
                    set_statusbar_text(STATUSBAR, "Recommended Gaming Profile Applied");
                    populate_tweaks(hwnd);
                }
                ID_BTN_BROWSE_GODMODE => {
                    if let Some(folder) = browse_folder_dialog(hwnd, "Select GodMode Target Directory") {
                        set_text(EDIT_GODMODE_PATH, &folder);
                    }
                }
                ID_BTN_CREATE_GODMODE => {
                    let path = get_text(EDIT_GODMODE_PATH);
                    let p_arg = if path.trim().is_empty() { None } else { Some(path.trim()) };
                    match core::create_godmode_shortcut(p_arg) {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            set_statusbar_text(STATUSBAR, "GodMode folder created successfully");
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_REFRESH | IDM_VIEW_REFRESH => {
                    populate_tweaks(hwnd);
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
                        "Titan",
                        "1.0.0",
                        "Modern System Customizer & Kernel Optimizer. Precision multimedia timer resolution, foreground quantum boosting, power schemes, and GodMode controls.",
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

unsafe fn populate_tweaks(_hwnd: HWND) {
    clear_listview(LV_TWEAKS);
    let rep = core::get_system_report();
    append_log(EDIT_LOG, &format!("[*] Reading system customization state (Active Scheme: {})...\r\n", rep.active_power_plan));

    for (idx, t) in rep.tweaks.iter().enumerate() {
        let row = add_listview_row(LV_TWEAKS, idx as i32, &format!("{}", idx + 1));
        set_listview_subitem(LV_TWEAKS, row, 1, &t.name);
        set_listview_subitem(LV_TWEAKS, row, 2, &t.category);
        set_listview_subitem(LV_TWEAKS, row, 3, if t.enabled { "OPTIMIZED" } else { "DEFAULT" });
        set_listview_subitem(LV_TWEAKS, row, 4, &t.registry_path);
    }

    set_statusbar_text(STATUSBAR, &format!("Active Plan: {} | Timer: {:.3} ms | Tweaks: {}", rep.active_power_plan, rep.timer_status.current_resolution_ms, rep.tweaks.len()));
}
