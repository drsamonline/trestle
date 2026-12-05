//! Pure Win32 Subsystem 2 GUI for unveil (Windows 10 Style with Menus, File Selection & ListView)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_SRC: HWND = 0;
static mut EDIT_DST: HWND = 0;
static mut LV_CONTENTS: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_ZIP_SLIP: HWND = 0;
static mut CHK_OVERWRITE: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_BROWSE_SRC: usize = 101;
const ID_BTN_BROWSE_DST: usize = 102;
const ID_BTN_DETECT: usize = 103;
const ID_BTN_LIST: usize = 104;
const ID_BTN_EXTRACT: usize = 105;
const ID_BTN_CLEAR: usize = 106;

const ID_CHK_ZIP_SLIP: usize = 201;
const ID_CHK_OVERWRITE: usize = 202;

const ID_MENU_EXTRACT: usize = 301;
const ID_MENU_LIST: usize = 302;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("UNVEIL_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Unveil_Modern_WindowClass");
        let title = to_wide("Unveil - Universal Archive & Installer Extractor");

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
            "Unveil Universal Extractor",
            &[
                ("Extract All Files...\tCtrl+E", ID_MENU_EXTRACT),
                ("List Contents Only\tCtrl+L", ID_MENU_LIST),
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
        ID_BTN_EXTRACT => ButtonKind::Primary,
        ID_BTN_LIST => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: File & Extraction Target Selection
            create_groupbox(hwnd, " Archive / Installer Selection (Supports Drag & Drop) ", 16, 70, 812, 100, theme.font_semibold);

            // Row 1: Archive Source
            create_label(hwnd, "Archive File:", 32, 94, 85, 20, theme.font_regular);
            EDIT_SRC = create_edit(hwnd, "", 401, 120, 92, 570, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse...", ID_BTN_BROWSE_SRC, 700, 91, 110, 26);

            // Row 2: Destination Folder
            create_label(hwnd, "Extract To:", 32, 134, 85, 20, theme.font_regular);
            EDIT_DST = create_edit(hwnd, "C:\\Extracted", 402, 120, 132, 570, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse Folder...", ID_BTN_BROWSE_DST, 700, 131, 110, 26);

            // GroupBox 2: Practical Security & Extraction Options
            create_groupbox(hwnd, " Security Options & Extraction Flags ", 16, 178, 812, 60, theme.font_semibold);
            CHK_ZIP_SLIP = create_checkbox(hwnd, "Sanitize Zip-Slip Path Traversal (Security)", ID_CHK_ZIP_SLIP, 32, 202, 280, 24, true, theme.font_regular);
            CHK_OVERWRITE = create_checkbox(hwnd, "Overwrite Existing Files Without Prompt", ID_CHK_OVERWRITE, 320, 202, 270, 24, false, theme.font_regular);
            create_win10_button(hwnd, "Detect Format", ID_BTN_DETECT, 600, 200, 105, 26);
            create_win10_button(hwnd, "Extract All", ID_BTN_EXTRACT, 715, 200, 95, 26);

            // Multi-Column ListView for Archive Contents
            create_label(hwnd, "Archive Central Directory & Package Manifest:", 16, 246, 320, 20, theme.font_semibold);
            LV_CONTENTS = create_listview(hwnd, 501, 16, 268, 812, 220, theme.font_regular);
            add_listview_column(LV_CONTENTS, 0, "#", 45);
            add_listview_column(LV_CONTENTS, 1, "File / Entry Path", 380);
            add_listview_column(LV_CONTENTS, 2, "Uncompressed Size", 130);
            add_listview_column(LV_CONTENTS, 3, "Compressed Size", 130);
            add_listview_column(LV_CONTENTS, 4, "Entry Type", 100);

            // Log Console
            create_label(hwnd, "Activity Stream & Extraction Log:", 16, 494, 250, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 516, 812, 120, theme.font_mono);

            // Status Bar at the bottom
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Drag and drop any archive (.zip, .7z, .rar, .cab, .msi, .exe) to inspect", theme.font_regular);

            append_log(EDIT_LOG, "[*] Unveil Universal Archive & Installer Extractor ready.\r\n");
            append_log(EDIT_LOG, "[*] Drag & drop files onto this window or click 'Browse...' to select an archive.\r\n");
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
                "UNVEIL",
                "Universal Archive & Installer Inspection / Decompression Studio",
                "ARCHIVE & EXTRACTION",
                rgb(107, 76, 154),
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
                append_log(EDIT_LOG, &format!("[*] File dropped: {}\r\n", file_path));
                handle_detect(hwnd, &file_path);
                handle_list(hwnd, &file_path);
            }
            0
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            match id {
                ID_BTN_BROWSE_SRC | IDM_FILE_OPEN => {
                    let filter = "Archives & Installers (*.zip;*.7z;*.rar;*.cab;*.msi;*.tar;*.gz;*.exe)|*.zip;*.7z;*.rar;*.cab;*.msi;*.tar;*.gz;*.exe|All Files (*.*)|*.*";
                    if let Some(path) = open_file_dialog(hwnd, filter, "Select Archive or Installer") {
                        set_text(EDIT_SRC, &path);
                        append_log(EDIT_LOG, &format!("[*] Selected archive: {}\r\n", path));
                        handle_detect(hwnd, &path);
                        handle_list(hwnd, &path);
                    }
                }
                ID_BTN_BROWSE_DST => {
                    if let Some(folder) = browse_folder_dialog(hwnd, "Select Extraction Target Directory") {
                        set_text(EDIT_DST, &folder);
                    }
                }
                ID_BTN_DETECT => {
                    let src = get_text(EDIT_SRC);
                    if src.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please browse or drop an archive file first.\r\n");
                    } else {
                        handle_detect(hwnd, src.trim());
                    }
                }
                ID_BTN_LIST | ID_MENU_LIST => {
                    let src = get_text(EDIT_SRC);
                    if src.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please browse or drop an archive file first.\r\n");
                    } else {
                        handle_list(hwnd, src.trim());
                    }
                }
                ID_BTN_EXTRACT | ID_MENU_EXTRACT => {
                    let src = get_text(EDIT_SRC);
                    let dst = get_text(EDIT_DST);
                    if src.trim().is_empty() || dst.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Both source archive and extraction destination directory are required.\r\n");
                    } else {
                        append_log(EDIT_LOG, &format!("[*] Extracting '{}' to '{}'...\r\n", src.trim(), dst.trim()));
                        set_statusbar_text(STATUSBAR, "Extracting payload...");
                        begin_busy(hwnd, 0, STATUSBAR, "Extracting...");
                        let outcome = core::extract_archive(src.trim(), dst.trim());
                        end_busy(hwnd, 0, STATUSBAR, outcome.is_ok(), "Finished");
                        match outcome {
                            Ok(count) => {
                                append_log(EDIT_LOG, &format!("[✓] Extraction finished: {} files successfully deployed to '{}'.\r\n", count, dst.trim()));
                                set_statusbar_text(STATUSBAR, &format!("Extracted {} files successfully to {}", count, dst.trim()));
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Extraction error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Extraction failed.");
                            }
                        }
                    }
                }
                IDM_EDIT_COPY => {
                    // Copy log to clipboard
                }
                IDM_EDIT_CLEAR | ID_BTN_CLEAR => {
                    set_text(EDIT_LOG, "");
                }
                IDM_VIEW_REFRESH => {
                    let src = get_text(EDIT_SRC);
                    if !src.trim().is_empty() {
                        handle_list(hwnd, src.trim());
                    }
                }
                IDM_FILE_EXIT => {
                    unsafe { PostQuitMessage(0); }
                }
                IDM_HELP_ABOUT => {
                    show_about_dialog(
                        hwnd,
                        "Unveil",
                        "1.0.0",
                        "Universal Archive & Installer Inspection / Decompression Studio with Zip-Slip path sanitization.",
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

unsafe fn handle_detect(_hwnd: HWND, file_path: &str) {
    match core::detect_format(file_path) {
        Ok(det) => {
            append_log(EDIT_LOG, &format!("=== ARCHIVE FORMAT DETECTED ===\r\n"));
            append_log(EDIT_LOG, &format!("Format:           {}\r\n", det.format));
            append_log(EDIT_LOG, &format!("Magic Signature:  {}\r\n", det.magic_header));
            append_log(EDIT_LOG, &format!("Installer Binary: {}\r\n", det.is_installer));
            append_log(EDIT_LOG, &format!("Compression:      {}\r\n", det.compression_type));
            append_log(EDIT_LOG, "===============================\r\n");
            set_statusbar_text(STATUSBAR, &format!("Format: {} | Signature: {}", det.format, det.magic_header));
        }
        Err(e) => {
            append_log(EDIT_LOG, &format!("[!] Detection error: {}\r\n", e));
        }
    }
}

unsafe fn handle_list(_hwnd: HWND, file_path: &str) {
    clear_listview(LV_CONTENTS);
    match core::list_archive(file_path) {
        Ok(entries) => {
            append_log(EDIT_LOG, &format!("[*] Loaded {} archive entries into file catalog.\r\n", entries.len()));
            for (idx, e) in entries.iter().enumerate() {
                let row = add_listview_row(LV_CONTENTS, idx as i32, &format!("{}", idx + 1));
                set_listview_subitem(LV_CONTENTS, row, 1, &e.path);
                set_listview_subitem(LV_CONTENTS, row, 2, &format!("{} bytes", e.uncompressed_size));
                set_listview_subitem(LV_CONTENTS, row, 3, &format!("{} bytes", e.compressed_size));
                set_listview_subitem(LV_CONTENTS, row, 4, if e.is_directory { "Directory" } else { "File" });
            }
            set_statusbar_text(STATUSBAR, &format!("Total Entries: {} | Ready", entries.len()));
        }
        Err(e) => {
            append_log(EDIT_LOG, &format!("[!] Error reading archive central directory: {}\r\n", e));
        }
    }
}
