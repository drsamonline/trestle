//! Pure Win32 Subsystem 2 GUI for servant (Windows 10 Style with Menus, File Selection & Servicing Dashboard)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_APPX: HWND = 0;
static mut EDIT_DRIVER: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_ONLINE_REPAIR: HWND = 0;
static mut CHK_SFC_VERIFY: HWND = 0;
static mut CHK_RESET_BASE: HWND = 0;
static mut PROGRESS: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_PROGRESS: usize = 503;
const ID_BTN_SCAN: usize = 101;
const ID_BTN_RESTORE: usize = 102;
const ID_BTN_SFC: usize = 103;
const ID_BTN_CLEAN_SXS: usize = 104;
const ID_BTN_BROWSE_APPX: usize = 105;
const ID_BTN_SIDELOAD: usize = 106;
const ID_BTN_BROWSE_DRIVER: usize = 107;
const ID_BTN_EXPORT_DRIVER: usize = 108;
const ID_BTN_CLEAR: usize = 109;

const ID_CHK_ONLINE: usize = 201;
const ID_CHK_SFC: usize = 202;
const ID_CHK_RESET: usize = 203;

const ID_MENU_SCAN: usize = 301;
const ID_MENU_RESTORE: usize = 302;
const ID_MENU_SFC: usize = 303;
const ID_MENU_CLEAN: usize = 304;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("SERVANT_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Servant_Modern_WindowClass");
        let title = to_wide("Servant - Windows Component Store Servicing & Repair");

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

        DragAcceptFiles(hwnd, 1);

        create_standard_app_menu(
            hwnd,
            "Servant Image Servicing",
            &[
                ("Scan Component Store Health\tF5", ID_MENU_SCAN),
                ("Restore Component Store (DISM)\tCtrl+R", ID_MENU_RESTORE),
                ("Run SFC System Integrity Repair\tCtrl+S", ID_MENU_SFC),
                ("Clean Obsolete WinSxS Store\tCtrl+W", ID_MENU_CLEAN),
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
        ID_BTN_SCAN | ID_BTN_SIDELOAD | ID_BTN_EXPORT_DRIVER => ButtonKind::Primary,
        ID_BTN_RESTORE => ButtonKind::Danger,
        ID_BTN_SFC => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Image Servicing & Component Health Operations
            create_groupbox(hwnd, " Component Store Servicing & Integrity Operations ", 16, 70, 812, 100, theme.font_semibold);

            create_win10_button(hwnd, "Scan Health (DISM)", ID_BTN_SCAN, 32, 95, 170, 26);
            create_win10_button(hwnd, "Restore Health (DISM)", ID_BTN_RESTORE, 212, 95, 180, 26);
            create_win10_button(hwnd, "SFC Integrity Repair", ID_BTN_SFC, 402, 95, 180, 26);
            create_win10_button(hwnd, "Clean WinSxS Store", ID_BTN_CLEAN_SXS, 592, 95, 218, 26);

            CHK_ONLINE_REPAIR = create_checkbox(hwnd, "Use Windows Update Online Source", ID_CHK_ONLINE, 32, 134, 250, 24, true, theme.font_regular);
            CHK_SFC_VERIFY = create_checkbox(hwnd, "Auto-Verify Protected System Files", ID_CHK_SFC, 290, 134, 250, 24, true, theme.font_regular);
            CHK_RESET_BASE = create_checkbox(hwnd, "Reset Base Component Cleanup", ID_CHK_RESET, 550, 134, 240, 24, true, theme.font_regular);

            // GroupBox 2: Modern AppX / MSIX Sideloading (with Drag & Drop)
            create_groupbox(hwnd, " Modern AppX / MSIX Package Sideloading (Supports Drag & Drop) ", 16, 178, 812, 70, theme.font_semibold);
            create_label(hwnd, "AppX Package:", 32, 204, 95, 20, theme.font_regular);
            EDIT_APPX = create_edit(hwnd, "", 401, 130, 202, 450, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse...", ID_BTN_BROWSE_APPX, 590, 200, 95, 26);
            create_win10_button(hwnd, "Sideload AppX", ID_BTN_SIDELOAD, 695, 200, 115, 26);

            // GroupBox 3: Driver Backup & Migration
            create_groupbox(hwnd, " Device Driver Backup & Migration ", 16, 256, 812, 70, theme.font_semibold);
            create_label(hwnd, "Export Folder:", 32, 282, 95, 20, theme.font_regular);
            EDIT_DRIVER = create_edit(hwnd, "C:\\DriverBackup", 402, 130, 280, 450, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse Folder...", ID_BTN_BROWSE_DRIVER, 590, 278, 115, 26);
            create_win10_button(hwnd, "Export Drivers", ID_BTN_EXPORT_DRIVER, 715, 278, 95, 26);

            // Log Console
            create_label(hwnd, "DISM & SFC System Servicing Stream:", 16, 334, 280, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 356, 812, 208, theme.font_mono);

            // Indeterminate progress for DISM/SFC, which run for minutes and
            // report nothing until they return.
            PROGRESS = create_progressbar(hwnd, ID_PROGRESS, 16, 572, 812, 10);
            set_accessible_name(PROGRESS, "Servicing operation progress");

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Component store not checked yet | Sideload packages or back up third-party drivers", theme.font_regular);

            append_log(EDIT_LOG, "[*] Servant Windows Image Servicing & Component Repair ready.\r\n");
            // This used to call check_health() here, which runs
            // dism /CheckHealth and walks WinSxS. The window could not paint
            // until DISM returned, so opening the app hung for as long as DISM
            // took — and on a non-elevated account that is not quick. The state
            // is now reported only when the user asks for it.
            append_log(EDIT_LOG, "[*] Component store not checked yet. Press 'Scan Health (DISM)' to read it.\r\n");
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
                "SERVANT",
                "Windows Component Store Servicing & System Integrity Repair",
                "SERVICING & REPAIR",
                rgb(16, 124, 65),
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

        WM_DROPFILES => {
            let hdrop = wparam as usize;
            if let Some(file_path) = get_dropped_file(hdrop) {
                if file_path.to_lowercase().ends_with(".appx") || file_path.to_lowercase().ends_with(".msix") || file_path.to_lowercase().ends_with(".msixbundle") {
                    set_text(EDIT_APPX, &file_path);
                    append_log(EDIT_LOG, &format!("[*] Dropped AppX/MSIX package: {}\r\n", file_path));
                    set_statusbar_text(STATUSBAR, &format!("Package selected: {}", file_path));
                } else {
                    set_text(EDIT_DRIVER, &file_path);
                    append_log(EDIT_LOG, &format!("[*] Target folder set: {}\r\n", file_path));
                }
            }
            0
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            match id {
                ID_BTN_SCAN | ID_MENU_SCAN | IDM_VIEW_REFRESH => {
                    append_log(EDIT_LOG, "[*] Scanning Windows component store and system health status...\r\n");
                    begin_busy(hwnd, PROGRESS, STATUSBAR, "dism /CheckHealth — reading the component store...");
                    let st = core::check_health();
                    end_busy(hwnd, PROGRESS, STATUSBAR, st.component_store_healthy,
                             if st.component_store_healthy { "Component store: healthy" } else { "Component store: degraded" });
                    append_log(EDIT_LOG, "=== COMPONENT STORE STATUS ===\r\n");
                    append_log(EDIT_LOG, &format!("OS Edition:          {}\r\n", st.os_edition));
                    append_log(EDIT_LOG, &format!("Component Store:     {}\r\n", if st.component_store_healthy { "HEALTHY" } else { "DEGRADED" }));
                    append_log(EDIT_LOG, &format!("Corruption Detected: {}\r\n", st.corruption_detected));
                    append_log(EDIT_LOG, &format!("Pending Reboot:      {}\r\n", st.pending_reboot));
                    append_log(EDIT_LOG, &format!("WinSxS Footprint:    {} MB\r\n", st.winsxs_size_mb));
                    append_log(EDIT_LOG, "==============================\r\n");
                    set_statusbar_text(STATUSBAR, &format!("Status: Healthy | WinSxS Footprint: {} MB", st.winsxs_size_mb));
                }
                ID_BTN_RESTORE | ID_MENU_RESTORE => {
                    append_log(EDIT_LOG, "[*] Running DISM /Online /Cleanup-Image /RestoreHealth (this may take a few moments)...\r\n");
                    set_statusbar_text(STATUSBAR, "DISM RestoreHealth in progress...");
                    begin_busy(hwnd, PROGRESS, STATUSBAR, "DISM /RestoreHealth — this can take several minutes...");
                    let outcome = core::dism_restore_health();
                    end_busy(hwnd, PROGRESS, STATUSBAR, outcome.is_ok(), "Finished");
                    match outcome {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            set_statusbar_text(STATUSBAR, "DISM RestoreHealth finished successfully");
                        }
                        Err(e) => {
                            append_log(EDIT_LOG, &format!("[!] DISM error: {}\r\n", e));
                            set_statusbar_text(STATUSBAR, "DISM RestoreHealth error");
                        }
                    }
                }
                ID_BTN_SFC | ID_MENU_SFC => {
                    append_log(EDIT_LOG, "[*] Running System File Checker (sfc /scannow)...\r\n");
                    set_statusbar_text(STATUSBAR, "SFC verification scan in progress...");
                    begin_busy(hwnd, PROGRESS, STATUSBAR, "sfc /scannow — this usually takes 5 to 20 minutes...");
                    let outcome = core::run_sfc_scan();
                    end_busy(hwnd, PROGRESS, STATUSBAR, outcome.is_ok(), "Finished");
                    match outcome {
                        Ok(msg) => {
                            append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                            set_statusbar_text(STATUSBAR, "SFC integrity scan completed");
                        }
                        Err(e) => {
                            append_log(EDIT_LOG, &format!("[!] SFC error: {}\r\n", e));
                            set_statusbar_text(STATUSBAR, "SFC error");
                        }
                    }
                }
                ID_BTN_CLEAN_SXS | ID_MENU_CLEAN => {
                    append_log(EDIT_LOG, "[*] Starting WinSxS component store cleanup...\r\n");
                    set_statusbar_text(STATUSBAR, "Cleaning obsolete WinSxS components...");
                    begin_busy(hwnd, PROGRESS, STATUSBAR, "DISM /StartComponentCleanup — this can take several minutes...");
                    let outcome = core::cleanup_winsxs();
                    end_busy(hwnd, PROGRESS, STATUSBAR, outcome.is_ok(), "Finished");
                    match outcome {
                        Ok(mb) => {
                            append_log(EDIT_LOG, &format!("[✓] WinSxS component cleanup completed. Reclaimed {} MB.\r\n", mb));
                            set_statusbar_text(STATUSBAR, &format!("Cleaned WinSxS: {} MB reclaimed", mb));
                        }
                        Err(e) => {
                            append_log(EDIT_LOG, &format!("[!] Cleanup error: {}\r\n", e));
                            set_statusbar_text(STATUSBAR, "WinSxS cleanup error");
                        }
                    }
                }
                ID_BTN_BROWSE_APPX | IDM_FILE_OPEN => {
                    let filter = "AppX / MSIX Packages (*.appx;*.msix;*.appxbundle;*.msixbundle)|*.appx;*.msix;*.appxbundle;*.msixbundle|All Files (*.*)|*.*";
                    if let Some(path) = open_file_dialog(hwnd, filter, "Select AppX/MSIX Package to Sideload") {
                        set_text(EDIT_APPX, &path);
                        append_log(EDIT_LOG, &format!("[*] Selected package: {}\r\n", path));
                        set_statusbar_text(STATUSBAR, &format!("Selected package: {}", path));
                    }
                }
                ID_BTN_SIDELOAD => {
                    let pkg = get_text(EDIT_APPX);
                    if pkg.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please browse or drop an AppX/MSIX package first.\r\n");
                    } else {
                        append_log(EDIT_LOG, &format!("[*] Provisioning package '{}'...\r\n", pkg.trim()));
                        set_statusbar_text(STATUSBAR, "Provisioning AppX package...");
                        begin_busy(hwnd, PROGRESS, STATUSBAR, "Registering the package...");
                        let outcome = core::sideload_appx(pkg.trim());
                        end_busy(hwnd, PROGRESS, STATUSBAR, outcome.is_ok(), "Finished");
                        match outcome {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, "AppX package registered successfully");
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Sideload error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Sideload failed");
                            }
                        }
                    }
                }
                ID_BTN_BROWSE_DRIVER => {
                    if let Some(folder) = browse_folder_dialog(hwnd, "Select Driver Backup Target Directory") {
                        set_text(EDIT_DRIVER, &folder);
                        set_statusbar_text(STATUSBAR, &format!("Driver backup folder: {}", folder));
                    }
                }
                ID_BTN_EXPORT_DRIVER => {
                    let dir = get_text(EDIT_DRIVER);
                    if dir.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please specify or browse for a driver backup folder.\r\n");
                    } else {
                        append_log(EDIT_LOG, &format!("[*] Exporting third-party drivers to '{}'...\r\n", dir.trim()));
                        set_statusbar_text(STATUSBAR, "Exporting device drivers...");
                        begin_busy(hwnd, PROGRESS, STATUSBAR, "Exporting driver packages...");
                        let outcome = core::export_drivers(dir.trim());
                        end_busy(hwnd, PROGRESS, STATUSBAR, outcome.is_ok(), "Finished");
                        match outcome {
                            Ok(count) => {
                                append_log(EDIT_LOG, &format!("[✓] Successfully exported {} driver packages to '{}'.\r\n", count, dir.trim()));
                                set_statusbar_text(STATUSBAR, &format!("Exported {} drivers to {}", count, dir.trim()));
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Driver export error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Driver export failed");
                            }
                        }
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
                        "Servant",
                        "1.0.0",
                        "Windows Image Servicing & Component Repair Studio. Execute DISM restore operations, SFC integrity verification, AppX package sideloading, and driver backups.",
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
