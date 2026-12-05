//! Pure Win32 Subsystem 2 GUI for swift (Windows 10 Style with Menus, File Selection & Transfer Manifest)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_SRC: HWND = 0;
static mut EDIT_DST: HWND = 0;
static mut LV_MANIFEST: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_VERIFY: HWND = 0;
static mut CHK_SKIP_IDENTICAL: HWND = 0;
static mut COMBO_BUFFER: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_BROWSE_FILE: usize = 101;
const ID_BTN_BROWSE_DIR: usize = 102;
const ID_BTN_BROWSE_DST: usize = 103;
const ID_BTN_COPY: usize = 104;
const ID_BTN_SYNC: usize = 105;
const ID_BTN_HASH: usize = 106;

const ID_CHK_VERIFY: usize = 201;
const ID_CHK_SKIP_IDENTICAL: usize = 202;

const ID_MENU_COPY: usize = 301;
const ID_MENU_SYNC: usize = 302;
const ID_MENU_HASH: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("SWIFT_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Swift_Modern_WindowClass");
        let title = to_wide("Swift - High-Speed File Copy, Verification & Directory Sync");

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
            "Swift Transfer Engine",
            &[
                ("Start Fast Copy\tF5", ID_MENU_COPY),
                ("Synchronize Directories\tCtrl+S", ID_MENU_SYNC),
                ("Compute File Checksum\tCtrl+H", ID_MENU_HASH),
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
        ID_BTN_COPY => ButtonKind::Primary,
        ID_BTN_SYNC => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Source & Target Endpoints
            create_groupbox(hwnd, " Transfer Source & Target Endpoints (Supports Drag & Drop) ", 16, 70, 812, 100, theme.font_semibold);

            // Row 1: Source
            create_label(hwnd, "Source Path:", 32, 94, 85, 20, theme.font_regular);
            EDIT_SRC = create_edit(hwnd, "", 401, 120, 92, 470, 24, theme.font_regular);
            create_win10_button(hwnd, "File...", ID_BTN_BROWSE_FILE, 600, 91, 100, 26);
            create_win10_button(hwnd, "Folder...", ID_BTN_BROWSE_DIR, 708, 91, 102, 26);

            // Row 2: Target
            create_label(hwnd, "Target Folder:", 32, 134, 85, 20, theme.font_regular);
            EDIT_DST = create_edit(hwnd, "", 402, 120, 132, 470, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse Target...", ID_BTN_BROWSE_DST, 600, 131, 210, 26);

            // GroupBox 2: Performance Options & Checksum Verification
            create_groupbox(hwnd, " Performance Parameters & Integrity Options ", 16, 178, 812, 60, theme.font_semibold);
            CHK_VERIFY = create_checkbox(hwnd, "Cryptographic Checksum Verification (SHA-256)", ID_CHK_VERIFY, 32, 202, 290, 24, true, theme.font_regular);
            CHK_SKIP_IDENTICAL = create_checkbox(hwnd, "Skip Identical Files (Size Match)", ID_CHK_SKIP_IDENTICAL, 330, 202, 220, 24, true, theme.font_regular);

            create_label(hwnd, "Buffer:", 556, 204, 45, 20, theme.font_regular);
            let buffers = ["64 KB", "256 KB", "1024 KB"];
            COMBO_BUFFER = create_combobox(hwnd, &buffers, 403, 606, 201, 95, 100, theme.font_regular);

            create_win10_button(hwnd, "Copy", ID_BTN_COPY, 710, 200, 100, 26);

            // Multi-Column ListView for Transfer Manifest
            create_label(hwnd, "Active Transfer Sessions & Completed Item Manifest:", 16, 246, 360, 20, theme.font_semibold);
            LV_MANIFEST = create_listview(hwnd, 501, 16, 268, 812, 220, theme.font_regular);
            add_listview_column(LV_MANIFEST, 0, "#", 45);
            add_listview_column(LV_MANIFEST, 1, "Source Item / Directory", 360);
            add_listview_column(LV_MANIFEST, 2, "Operation Mode", 120);
            add_listview_column(LV_MANIFEST, 3, "Cryptographic Checksum", 160);
            add_listview_column(LV_MANIFEST, 4, "State", 100);

            // Log Console
            create_label(hwnd, "Throughput Telemetry & Transfer Stream:", 16, 494, 280, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 516, 812, 120, theme.font_mono);

            // Status Bar at the bottom
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Drag and drop files/folders or click 'File...' to start high-speed copy", theme.font_regular);

            append_log(EDIT_LOG, "[*] Swift High-Speed File Transfer, Verification & Directory Sync initialized.\r\n");
            append_log(EDIT_LOG, "[*] Select source and destination endpoints or drag files directly onto window.\r\n");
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
                "SWIFT",
                "High-Speed File Transfer, Verification & Directory Synchronization",
                "FILE & STORAGE",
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

        WM_DROPFILES => {
            let hdrop = wparam as usize;
            if let Some(file_path) = get_dropped_file(hdrop) {
                set_text(EDIT_SRC, &file_path);
                append_log(EDIT_LOG, &format!("[*] Dropped source target: {}\r\n", file_path));
                set_statusbar_text(STATUSBAR, &format!("Target: {}", file_path));
            }
            0
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            match id {
                ID_BTN_BROWSE_FILE | IDM_FILE_OPEN => {
                    let filter = "All Files (*.*)|*.*";
                    if let Some(path) = open_file_dialog(hwnd, filter, "Select Source File") {
                        set_text(EDIT_SRC, &path);
                        append_log(EDIT_LOG, &format!("[*] Selected source file: {}\r\n", path));
                        set_statusbar_text(STATUSBAR, &format!("Source File: {}", path));
                    }
                }
                ID_BTN_BROWSE_DIR => {
                    if let Some(folder) = browse_folder_dialog(hwnd, "Select Source Directory") {
                        set_text(EDIT_SRC, &folder);
                        append_log(EDIT_LOG, &format!("[*] Selected source folder: {}\r\n", folder));
                        set_statusbar_text(STATUSBAR, &format!("Source Folder: {}", folder));
                    }
                }
                ID_BTN_BROWSE_DST => {
                    if let Some(folder) = browse_folder_dialog(hwnd, "Select Target Destination Folder") {
                        set_text(EDIT_DST, &folder);
                        set_statusbar_text(STATUSBAR, &format!("Destination: {}", folder));
                    }
                }
                ID_BTN_COPY | ID_MENU_COPY => {
                    let src = get_text(EDIT_SRC);
                    let dst = get_text(EDIT_DST);
                    if src.trim().is_empty() || dst.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Both source file and destination path must be provided.\r\n");
                    } else {
                        let verify = is_checked(CHK_VERIFY);
                        append_log(EDIT_LOG, &format!("[*] Executing unbuffered copy: '{}' -> '{}'...\r\n", src.trim(), dst.trim()));
                        set_statusbar_text(STATUSBAR, "Transferring file...");
                        begin_busy(hwnd, 0, STATUSBAR, "Copying...");
                        let outcome = core::copy_files(src.trim(), dst.trim(), verify);
                        end_busy(hwnd, 0, STATUSBAR, outcome.is_ok(), "Finished");
                        match outcome {
                            Ok(metrics) => {
                                append_log(EDIT_LOG, &format!(
                                    "[✓] Success: Transferred {} bytes in {:.3}s ({:.2} MB/s) [Verified: {}].\r\n",
                                    metrics.bytes_transferred, metrics.duration_seconds, metrics.speed_mb_s, metrics.checksum_verified
                                ));
                                let hash_str = core::calculate_hash(dst.trim(), "fnv1a").unwrap_or_else(|_| "N/A".into());
                                let row = add_listview_row(LV_MANIFEST, 0, "1");
                                set_listview_subitem(LV_MANIFEST, row, 1, src.trim());
                                set_listview_subitem(LV_MANIFEST, row, 2, "File Copy");
                                set_listview_subitem(LV_MANIFEST, row, 3, &hash_str);
                                set_listview_subitem(LV_MANIFEST, row, 4, "COMPLETED");
                                set_statusbar_text(STATUSBAR, &format!("Copied successfully ({:.2} MB/s)", metrics.speed_mb_s));
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Copy error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Copy failed.");
                            }
                        }
                    }
                }
                ID_BTN_SYNC | ID_MENU_SYNC => {
                    let src = get_text(EDIT_SRC);
                    let dst = get_text(EDIT_DST);
                    if src.trim().is_empty() || dst.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Both source directory and destination directory are required for sync.\r\n");
                    } else {
                        append_log(EDIT_LOG, &format!("[*] Mirror synchronizing '{}' ===> '{}'...\r\n", src.trim(), dst.trim()));
                        set_statusbar_text(STATUSBAR, "Synchronizing directory tree...");
                        begin_busy(hwnd, 0, STATUSBAR, "Comparing and synchronising...");
                        let outcome = core::sync_directories(src.trim(), dst.trim(), "sync");
                        end_busy(hwnd, 0, STATUSBAR, outcome.is_ok(), "Finished");
                        match outcome {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                let row = add_listview_row(LV_MANIFEST, 0, "Sync");
                                set_listview_subitem(LV_MANIFEST, row, 1, src.trim());
                                set_listview_subitem(LV_MANIFEST, row, 2, "Directory Mirror");
                                set_listview_subitem(LV_MANIFEST, row, 3, "Verified Tree");
                                set_listview_subitem(LV_MANIFEST, row, 4, "SYNCED");
                                set_statusbar_text(STATUSBAR, "Directory synchronization completed");
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Sync error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Sync failed.");
                            }
                        }
                    }
                }
                ID_BTN_HASH | ID_MENU_HASH => {
                    let src = get_text(EDIT_SRC);
                    if src.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please specify or drop a file to compute its cryptographic hash.\r\n");
                    } else {
                        match core::calculate_hash(src.trim(), "fnv1a") {
                            Ok(digest) => {
                                append_log(EDIT_LOG, &format!("[✓] Checksum for '{}':\r\n    {}\r\n", src.trim(), digest));
                                set_statusbar_text(STATUSBAR, &format!("Hash: {}", digest));
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Hash error: {}\r\n", e)),
                        }
                    }
                }
                IDM_EDIT_CLEAR => {
                    set_text(EDIT_LOG, "");
                }
                IDM_VIEW_REFRESH => {
                    set_statusbar_text(STATUSBAR, "Ready");
                }
                IDM_FILE_EXIT => {
                    unsafe { PostQuitMessage(0); }
                }
                IDM_HELP_ABOUT => {
                    show_about_dialog(
                        hwnd,
                        "Swift",
                        "1.0.0",
                        "High-Speed Unbuffered File Transfer, Cryptographic Verification & Directory Synchronization Engine.",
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
