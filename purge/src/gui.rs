//! Pure Win32 Subsystem 2 GUI for purge (Windows 10 Style with Menus, Policy Checkboxes & Service ListView)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut COMBO_PROFILE: HWND = 0;
static mut EDIT_FILTER: HWND = 0;
static mut LV_POLICIES: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_TELEMETRY: HWND = 0;
static mut CHK_CONSUMER: HWND = 0;
static mut CHK_ADV_ID: HWND = 0;
static mut CHK_LONG_PATHS: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_PROFILE: usize = 101;
const ID_BTN_SERVICES: usize = 102;
const ID_BTN_XBOX: usize = 103;
const ID_BTN_PURGE_APPX: usize = 104;
const ID_BTN_AUDIT: usize = 105;
const ID_BTN_CLEAR: usize = 106;

const ID_CHK_TELEMETRY: usize = 201;
const ID_CHK_CONSUMER: usize = 202;
const ID_CHK_ADV_ID: usize = 203;
const ID_CHK_LONG_PATHS: usize = 204;

const ID_MENU_STRICT: usize = 301;
const ID_MENU_BALANCED: usize = 302;
const ID_MENU_AUDIT: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("PURGE_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Purge_Modern_WindowClass");
        let title = to_wide("Purge - Windows OS Debloater & Privacy Purifier");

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
            "Purge Debloater",
            &[
                ("Apply Strict Privacy Profile\tCtrl+1", ID_MENU_STRICT),
                ("Apply Balanced Profile\tCtrl+2", ID_MENU_BALANCED),
                ("Run Complete System Privacy Audit\tF5", ID_MENU_AUDIT),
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
        ID_BTN_PROFILE => ButtonKind::Primary,
        ID_BTN_PURGE_APPX => ButtonKind::Danger,
        ID_BTN_AUDIT => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Privacy Profile Selection & AppX Bloat Filter
            create_groupbox(hwnd, " Privacy Profiles & Package Selection ", 16, 70, 812, 100, theme.font_semibold);

            // Row 1: Profile Dropdown
            create_label(hwnd, "Privacy Profile:", 32, 94, 90, 20, theme.font_regular);
            let profiles = [
                "Strict (Recommended - Block All Telemetry)",
                "Balanced (Essential Telemetry Suppression)",
                "Basic (Advertising & Long Paths Only)",
            ];
            COMBO_PROFILE = create_combobox(hwnd, &profiles, 401, 130, 91, 310, 150, theme.font_regular);
            create_win10_button(hwnd, "Apply Profile", ID_BTN_PROFILE, 450, 90, 110, 26);
            create_win10_button(hwnd, "Disable Telemetry", ID_BTN_SERVICES, 570, 90, 130, 26);
            create_win10_button(hwnd, "Decouple Xbox", ID_BTN_XBOX, 710, 90, 105, 26);

            // Row 2: AppX Bloat Filter
            create_label(hwnd, "AppX Packages:", 32, 134, 90, 20, theme.font_regular);
            EDIT_FILTER = create_edit(
                hwnd,
                "Microsoft.BingNews, Microsoft.GetHelp, Microsoft.WindowsFeedbackHub, Microsoft.SkypeApp, Microsoft.XboxApp",
                402, 130, 132, 530, 24, theme.font_regular,
            );
            create_win10_button(hwnd, "Purge AppX", ID_BTN_PURGE_APPX, 670, 130, 145, 26);

            // GroupBox 2: Practical Policy Checkboxes
            create_groupbox(hwnd, " Real-Time Policy Hardening Flags ", 16, 178, 812, 60, theme.font_semibold);
            CHK_TELEMETRY = create_checkbox(hwnd, "AllowTelemetry = 0", ID_CHK_TELEMETRY, 32, 202, 160, 24, true, theme.font_regular);
            CHK_CONSUMER = create_checkbox(hwnd, "Disable Consumer Features", ID_CHK_CONSUMER, 200, 202, 185, 24, true, theme.font_regular);
            CHK_ADV_ID = create_checkbox(hwnd, "Disable Advertising ID", ID_CHK_ADV_ID, 395, 202, 165, 24, true, theme.font_regular);
            CHK_LONG_PATHS = create_checkbox(hwnd, "Enable Long Paths", ID_CHK_LONG_PATHS, 570, 202, 140, 24, true, theme.font_regular);
            create_win10_button(hwnd, "Audit", ID_BTN_AUDIT, 720, 200, 95, 26);

            // Multi-Column ListView for Privacy Policies & System Services
            create_label(hwnd, "System Privacy Policies & Decoupled Background Services:", 16, 246, 380, 20, theme.font_semibold);
            LV_POLICIES = create_listview(hwnd, 501, 16, 268, 812, 200, theme.font_regular);
            add_listview_column(LV_POLICIES, 0, "#", 40);
            add_listview_column(LV_POLICIES, 1, "Policy / Service Identifier", 280);
            add_listview_column(LV_POLICIES, 2, "Category", 140);
            add_listview_column(LV_POLICIES, 3, "Current State", 130);
            add_listview_column(LV_POLICIES, 4, "Registry Target / SCM Status", 200);

            // Log Console
            create_label(hwnd, "Audit Telemetry & System Modification Stream:", 16, 476, 300, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 498, 812, 138, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Privacy Profile: Strict | 8 system services evaluated", theme.font_regular);

            populate_audit(hwnd);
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
                "PURGE",
                "Windows OS Debloater & Privacy Hardening Purifier",
                "DEBLOATER & PRIVACY",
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
                ID_BTN_PROFILE => {
                    let prof = get_combobox_text(COMBO_PROFILE);
                    let prof_id = if prof.starts_with("Strict") {
                        "strict"
                    } else if prof.starts_with("Balanced") {
                        "balanced"
                    } else {
                        "basic"
                    };
                    append_log(EDIT_LOG, &format!("[*] Applying profile: {}...\r\n", prof_id));
                    match core::apply_privacy_profile(prof_id) {
                        Ok(res) => {
                            append_log(EDIT_LOG, &format!("[✓] Profile Applied: {}\r\n", res.message));
                            set_statusbar_text(STATUSBAR, &format!("Profile applied: {} policies", res.affected_items));
                            populate_audit(hwnd);
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error applying profile: {}\r\n", e)),
                    }
                }
                ID_BTN_SERVICES => {
                    append_log(EDIT_LOG, "[*] Disabling Windows diagnostic tracking services...\r\n");
                    match core::disable_telemetry_services() {
                        Ok(res) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", res.message));
                            set_statusbar_text(STATUSBAR, "Telemetry services suppressed");
                            populate_audit(hwnd);
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_XBOX => {
                    append_log(EDIT_LOG, "[*] Decoupling Xbox background services...\r\n");
                    match core::decouple_xbox_services() {
                        Ok(res) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", res.message));
                            set_statusbar_text(STATUSBAR, "Xbox services disabled");
                            populate_audit(hwnd);
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                    }
                }
                ID_BTN_PURGE_APPX => {
                    let filter_str = get_text(EDIT_FILTER);
                    append_log(EDIT_LOG, &format!("[*] Purging AppX packages: {}...\r\n", filter_str));
                    set_statusbar_text(STATUSBAR, "Unprovisioning AppX bloat packages...");
                    match core::purge_bloat_packages(Some(&filter_str)) {
                        Ok(res) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", res.message));
                            set_statusbar_text(STATUSBAR, &format!("Purged {} packages", res.affected_items));
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] AppX Purge error: {}\r\n", e)),
                    }
                }
                ID_BTN_AUDIT | ID_MENU_AUDIT | IDM_VIEW_REFRESH => {
                    populate_audit(hwnd);
                }
                ID_MENU_STRICT => {
                    let _ = core::apply_privacy_profile("strict");
                    populate_audit(hwnd);
                }
                ID_MENU_BALANCED => {
                    let _ = core::apply_privacy_profile("balanced");
                    populate_audit(hwnd);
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
                        "Purge",
                        "1.0.0",
                        "Windows OS Debloater & Privacy Purifier. Real registry enforcement, telemetry service decoupling, and AppX consumer bloat unprovisioning.",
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

unsafe fn populate_audit(_hwnd: HWND) {
    clear_listview(LV_POLICIES);
    let audit = core::get_purge_report();
    append_log(EDIT_LOG, "=== AUDITING WINDOWS PRIVACY & SERVICES ===\r\n");

    let mut row_idx = 0;
    for pol in &audit.privacy_policies {
        let row = add_listview_row(LV_POLICIES, row_idx, &format!("{}", row_idx + 1));
        set_listview_subitem(LV_POLICIES, row, 1, &pol.value_name);
        set_listview_subitem(LV_POLICIES, row, 2, "Registry Policy");
        set_listview_subitem(LV_POLICIES, row, 3, if pol.is_enforced { "ENFORCED" } else { "EXPOSED" });
        set_listview_subitem(LV_POLICIES, row, 4, &pol.key);
        row_idx += 1;
    }

    for svc in &audit.services {
        let row = add_listview_row(LV_POLICIES, row_idx, &format!("{}", row_idx + 1));
        set_listview_subitem(LV_POLICIES, row, 1, &svc.display_name);
        set_listview_subitem(LV_POLICIES, row, 2, &svc.category);
        set_listview_subitem(LV_POLICIES, row, 3, if svc.is_disabled { "DISABLED" } else { "ACTIVE" });
        set_listview_subitem(LV_POLICIES, row, 4, &svc.name);
        row_idx += 1;
    }

    set_statusbar_text(STATUSBAR, &format!("Audit: {} Policies | {} Services Monitored", audit.privacy_policies.len(), audit.services.len()));
}
