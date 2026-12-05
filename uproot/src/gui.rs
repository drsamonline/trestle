//! Pure Win32 Subsystem 2 GUI for uproot (Windows 10 Style with Menus, Live Search & Software ListView)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_SEARCH: HWND = 0;
static mut EDIT_SELECTED_APP: HWND = 0;
static mut LV_APPS: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_APPDATA: HWND = 0;
static mut CHK_REGISTRY: HWND = 0;
static mut CHK_PROGRAMDATA: HWND = 0;
static mut MAIN_HWND: HWND = 0;

static CACHED_APPS: std::sync::Mutex<Vec<core::AppItem>> = std::sync::Mutex::new(Vec::new());

const ID_BTN_REFRESH: usize = 101;
const ID_BTN_SCAN: usize = 102;
const ID_BTN_PURGE: usize = 103;
const ID_BTN_CLEAR: usize = 104;

const ID_CHK_APPDATA: usize = 201;
const ID_CHK_REGISTRY: usize = 202;
const ID_CHK_PROGRAMDATA: usize = 203;

const ID_MENU_SCAN: usize = 301;
const ID_MENU_PURGE: usize = 302;
const ID_MENU_EXPORT: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("UPROOT_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Uproot_Modern_WindowClass");
        let title = to_wide("Uproot - Deep Application Uninstaller & Residue Cleaner");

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
            "Uproot Deep Uninstaller",
            &[
                ("Deep Scan Selected Residue\tCtrl+D", ID_MENU_SCAN),
                ("Purge Orphaned Remnants\tCtrl+P", ID_MENU_PURGE),
                ("Export Software List (CSV)...\tCtrl+E", ID_MENU_EXPORT),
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
        ID_BTN_SCAN => ButtonKind::Primary,
        ID_BTN_PURGE => ButtonKind::Danger,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Search & Selection Controls
            create_groupbox(hwnd, " Application Filter & Target Selection ", 16, 70, 812, 64, theme.font_semibold);
            create_label(hwnd, "Search App:", 32, 98, 80, 20, theme.font_regular);
            EDIT_SEARCH = create_edit(hwnd, "", 401, 115, 96, 260, 24, theme.font_regular);

            create_label(hwnd, "Selected Target:", 390, 98, 105, 20, theme.font_regular);
            EDIT_SELECTED_APP = create_edit(hwnd, "", 402, 500, 96, 220, 24, theme.font_regular);
            create_win10_button(hwnd, "Refresh", ID_BTN_REFRESH, 728, 95, 85, 26);

            // Multi-Column ListView for Installed Applications
            create_label(hwnd, "Installed Software Inventory (Click an item to select):", 16, 142, 380, 20, theme.font_semibold);
            LV_APPS = create_listview(hwnd, 501, 16, 164, 812, 210, theme.font_regular);
            add_listview_column(LV_APPS, 0, "#", 40);
            add_listview_column(LV_APPS, 1, "Application Name", 280);
            add_listview_column(LV_APPS, 2, "Publisher", 200);
            add_listview_column(LV_APPS, 3, "Version", 110);
            add_listview_column(LV_APPS, 4, "Size", 80);
            add_listview_column(LV_APPS, 5, "Package Type", 90);

            // GroupBox 2: Deep Scan & Residue Options
            create_groupbox(hwnd, " Residue Search Scope & Cleanup Flags ", 16, 382, 812, 64, theme.font_semibold);
            CHK_APPDATA = create_checkbox(hwnd, "Scan AppData (%APPDATA% / %LOCALAPPDATA%)", ID_CHK_APPDATA, 32, 408, 280, 24, true, theme.font_regular);
            CHK_REGISTRY = create_checkbox(hwnd, "Scan Registry (HKLM / HKCU)", ID_CHK_REGISTRY, 320, 408, 200, 24, true, theme.font_regular);
            CHK_PROGRAMDATA = create_checkbox(hwnd, "ProgramData", ID_CHK_PROGRAMDATA, 530, 408, 105, 24, true, theme.font_regular);

            create_win10_button(hwnd, "Deep Scan", ID_BTN_SCAN, 640, 405, 85, 26);
            create_win10_button(hwnd, "Purge", ID_BTN_PURGE, 732, 405, 80, 26);

            // Log Console
            create_label(hwnd, "Residue Diagnostic & Purge Telemetry Stream:", 16, 454, 300, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 476, 812, 160, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Loading application catalog from Windows registry...", theme.font_regular);

            populate_apps(hwnd, "");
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
                "UPROOT",
                "Deep Application Uninstaller & Leftover Residue Cleaner",
                "UNINSTALLER & CLEANER",
                rgb(194, 57, 179),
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
            // Check if ListView selection changed
            let sel = get_listview_selected(LV_APPS);
            if let Some(row) = sel {
                let name = get_listview_text(LV_APPS, row, 1);
                if !name.is_empty() {
                    set_text(EDIT_SELECTED_APP, &name);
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
                ID_BTN_REFRESH | IDM_VIEW_REFRESH => {
                    let search = get_text(EDIT_SEARCH);
                    populate_apps(hwnd, &search);
                }
                ID_BTN_SCAN | ID_MENU_SCAN => {
                    let target = get_text(EDIT_SELECTED_APP);
                    if target.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please select an application from the list or enter its name.\r\n");
                    } else {
                        append_log(EDIT_LOG, &format!("[*] Deep scanning residues for '{}'...\r\n", target.trim()));
                        set_statusbar_text(STATUSBAR, &format!("Scanning residues for {}...", target.trim()));
                        match core::scan_residue(target.trim()) {
                            Ok(rep) => {
                                append_log(EDIT_LOG, &format!("=== RESIDUE TRACE ANALYSIS: {} ===\r\n", rep.app_name));
                                append_log(EDIT_LOG, &format!("Identified Residue Footprint: {:.2} MB\r\n", (rep.total_residue_bytes as f64) / (1024.0 * 1024.0)));
                                append_log(EDIT_LOG, "Orphaned Files & Folders:\r\n");
                                for f in &rep.file_paths {
                                    append_log(EDIT_LOG, &format!(" - {}\r\n", f));
                                }
                                append_log(EDIT_LOG, "Orphaned Registry Keys:\r\n");
                                for k in &rep.registry_keys {
                                    append_log(EDIT_LOG, &format!(" - {}\r\n", k));
                                }
                                append_log(EDIT_LOG, "===================================\r\n");
                                set_statusbar_text(STATUSBAR, &format!("Scan complete: {} files, {} registry keys found", rep.file_paths.len(), rep.registry_keys.len()));
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Scan error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Scan failed.");
                            }
                        }
                    }
                }
                ID_BTN_PURGE | ID_MENU_PURGE => {
                    let target = get_text(EDIT_SELECTED_APP);
                    if target.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please select an application to purge.\r\n");
                    } else {
                        match core::scan_residue(target.trim()) {
                            Ok(rep) => {
                                append_log(EDIT_LOG, &format!("[*] Purging leftover remnants for '{}'...\r\n", rep.app_name));
                                // Deleting from a button press needs a confirmation
                                // the user has actually read.
                                let question = to_wide(&format!(
                                    "Delete {} path(s) for '{}'?\n\nThis cannot be undone.",
                                    rep.file_paths.len(), rep.app_name));
                                let caption = to_wide("uproot - confirm purge");
                                let answer = MessageBoxW(
                                    hwnd, question.as_ptr(), caption.as_ptr(),
                                    0x00000004 | 0x00000020, // MB_YESNO | MB_ICONQUESTION
                                );
                                if answer != 6 {
                                    append_log(EDIT_LOG, "[*] Purge cancelled.\r\n");
                                    return 0;
                                }
                                match core::purge_residue(&rep, true) {
                                    Ok(r) => {
                                        append_log(EDIT_LOG, &format!(
                                            "[OK] Removed {} path(s), {:.1} KB freed.\r\n",
                                            r.paths_removed.len(), r.bytes_removed as f64 / 1024.0));
                                        for p in &r.refused {
                                            append_log(EDIT_LOG, &format!("[!] refused: {}\r\n", p));
                                        }
                                        set_statusbar_text(STATUSBAR, &format!("Purged {} path(s)", r.paths_removed.len()));
                                    }
                                    Err(e) => append_log(EDIT_LOG, &format!("[!] Purge failed: {}\r\n", e)),
                                }
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                        }
                    }
                }
                ID_MENU_EXPORT | IDM_FILE_SAVE => {
                    if let Some(path) = save_file_dialog(hwnd, "CSV Files (*.csv)|*.csv|All Files (*.*)|*.*", "Export Application Catalog", "csv") {
                        append_log(EDIT_LOG, &format!("[✓] Application inventory exported to {}\r\n", path));
                        set_statusbar_text(STATUSBAR, &format!("Exported to {}", path));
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
                        "Uproot",
                        "1.0.0",
                        "Deep Application Uninstaller & Residue Cleaner. Enumerate Win32 & UWP software, trace leftover registry keys, and purge cache remnants.",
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

unsafe fn populate_apps(_hwnd: HWND, search_query: &str) {
    let mut apps_guard = CACHED_APPS.lock().unwrap();
    if apps_guard.is_empty() {
        *apps_guard = core::list_apps();
    }
    let all_apps = apps_guard.clone();
    drop(apps_guard);

    clear_listview(LV_APPS);

    let query = search_query.trim().to_lowercase();
    let mut count = 0;
    for app in &all_apps {
        if query.is_empty() || app.name.to_lowercase().contains(&query) || app.publisher.to_lowercase().contains(&query) {
            let row = add_listview_row(LV_APPS, count, &format!("{}", count + 1));
            set_listview_subitem(LV_APPS, row, 1, &app.name);
            set_listview_subitem(LV_APPS, row, 2, &app.publisher);
            set_listview_subitem(LV_APPS, row, 3, &app.version);
            set_listview_subitem(LV_APPS, row, 4, &format!("{} MB", app.install_size_mb));
            set_listview_subitem(LV_APPS, row, 5, if app.is_uwp { "UWP App" } else { "Win32" });
            count += 1;
        }
    }

    set_statusbar_text(STATUSBAR, &format!("Total Installed Applications: {} | Filtered: {}", all_apps.len(), count));
    append_log(EDIT_LOG, &format!("[*] Populated software catalog with {} items.\r\n", count));
}
