//! Pure Win32 Subsystem 2 GUI for ignite (Windows 10 Style with Menus, File Selection & BCD ListView)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_ISO: HWND = 0;
static mut EDIT_TIMEOUT: HWND = 0;
static mut COMBO_DRIVE: HWND = 0;
static mut COMBO_FS: HWND = 0;
static mut LV_BCD: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_SYNC_BOOT: HWND = 0;
static mut CHK_QUICK_FORMAT: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_BROWSE_ISO: usize = 101;
const ID_BTN_REFRESH_DISKS: usize = 102;
const ID_BTN_SET_TIMEOUT: usize = 103;
const ID_BTN_BURN_USB: usize = 104;
const ID_BTN_CLEAR: usize = 105;

const ID_CHK_SYNC_BOOT: usize = 201;
const ID_CHK_QUICK_FORMAT: usize = 202;

const ID_MENU_BURN: usize = 301;
const ID_MENU_REFRESH: usize = 302;
const ID_MENU_TIMEOUT: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("IGNITE_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Ignite_Modern_WindowClass");
        let title = to_wide("Ignite - Bootloader BCD Editor & Bootable Drive Creator");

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
            "Ignite Media Authoring",
            &[
                ("Author Bootable USB...\tF9", ID_MENU_BURN),
                ("Refresh Storage & BCD\tF5", ID_MENU_REFRESH),
                ("Apply Bootloader Timeout\tCtrl+T", ID_MENU_TIMEOUT),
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
        ID_BTN_BURN_USB => ButtonKind::Danger,
        ID_BTN_SET_TIMEOUT => ButtonKind::Primary,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: ISO Image & USB Target Media
            create_groupbox(hwnd, " ISO Disc Image & Removable Target Media (Supports Drag & Drop) ", 16, 70, 812, 100, theme.font_semibold);

            // Row 1: ISO File
            create_label(hwnd, "ISO Image:", 32, 94, 85, 20, theme.font_regular);
            EDIT_ISO = create_edit(hwnd, "", 401, 120, 92, 570, 24, theme.font_regular);
            create_win10_button(hwnd, "Browse ISO...", ID_BTN_BROWSE_ISO, 700, 91, 110, 26);

            // Row 2: Target Drive & Filesystem
            create_label(hwnd, "Target Drive:", 32, 134, 85, 20, theme.font_regular);
            let drive_items = ["C: [System Volume] (NTFS)", "D: [Removable USB] (FAT32)", "E: [Removable USB] (FAT32)"];
            COMBO_DRIVE = create_combobox(hwnd, &drive_items, 402, 120, 132, 230, 120, theme.font_regular);

            create_label(hwnd, "Filesystem:", 365, 134, 75, 20, theme.font_regular);
            let fs_items = ["FAT32 (UEFI Standard)", "NTFS (Supports >4GB WIM)"];
            COMBO_FS = create_combobox(hwnd, &fs_items, 403, 445, 132, 180, 100, theme.font_regular);

            create_win10_button(hwnd, "Burn Bootable USB", ID_BTN_BURN_USB, 640, 131, 170, 26);

            // GroupBox 2: BCD Boot Configuration & Practical Options
            create_groupbox(hwnd, " Windows BCD Bootloader Configuration & Authoring Flags ", 16, 178, 812, 60, theme.font_semibold);
            CHK_SYNC_BOOT = create_checkbox(hwnd, "Synchronize EFI / MBR Boot Sector", ID_CHK_SYNC_BOOT, 32, 202, 240, 24, true, theme.font_regular);
            CHK_QUICK_FORMAT = create_checkbox(hwnd, "Quick Format Volume", ID_CHK_QUICK_FORMAT, 280, 202, 160, 24, true, theme.font_regular);

            create_label(hwnd, "Timeout (sec):", 450, 204, 90, 20, theme.font_regular);
            EDIT_TIMEOUT = create_edit(hwnd, "30", 404, 545, 202, 65, 24, theme.font_regular);
            create_win10_button(hwnd, "Set Timeout", ID_BTN_SET_TIMEOUT, 620, 200, 95, 26);
            create_win10_button(hwnd, "Refresh", ID_BTN_REFRESH_DISKS, 725, 200, 85, 26);

            // Multi-Column ListView for BCD Boot Entries
            create_label(hwnd, "Windows BCD Store Bootloader Manifest:", 16, 246, 320, 20, theme.font_semibold);
            LV_BCD = create_listview(hwnd, 501, 16, 268, 812, 210, theme.font_regular);
            add_listview_column(LV_BCD, 0, "#", 40);
            add_listview_column(LV_BCD, 1, "BCD Identifier", 160);
            add_listview_column(LV_BCD, 2, "Bootloader Title", 240);
            add_listview_column(LV_BCD, 3, "Device Partition", 130);
            add_listview_column(LV_BCD, 4, "Bootloader Path", 160);
            add_listview_column(LV_BCD, 5, "Default", 70);

            // Log Console
            create_label(hwnd, "Media Authoring & BCD Operations Log:", 16, 484, 280, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 506, 812, 130, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Drag and drop an ISO disc image or select a USB drive to author bootable media", theme.font_regular);

            populate_bcd(hwnd);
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
                "IGNITE",
                "Bootloader BCD Editor & Bootable USB Media Authoring Studio",
                "BOOT & STORAGE",
                rgb(220, 80, 20),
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
                set_text(EDIT_ISO, &file_path);
                append_log(EDIT_LOG, &format!("[*] Dropped ISO image: {}\r\n", file_path));
                set_statusbar_text(STATUSBAR, &format!("Selected ISO: {}", file_path));
            }
            0
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;
            match id {
                ID_BTN_BROWSE_ISO | IDM_FILE_OPEN => {
                    let filter = "ISO Disc Images (*.iso)|*.iso|All Files (*.*)|*.*";
                    if let Some(path) = open_file_dialog(hwnd, filter, "Select Bootable ISO Disc Image") {
                        set_text(EDIT_ISO, &path);
                        append_log(EDIT_LOG, &format!("[*] Selected ISO: {}\r\n", path));
                        set_statusbar_text(STATUSBAR, &format!("Selected ISO: {}", path));
                    }
                }
                ID_BTN_SET_TIMEOUT | ID_MENU_TIMEOUT => {
                    let text = get_text(EDIT_TIMEOUT);
                    if let Ok(sec) = text.trim().parse::<u32>() {
                        match core::set_timeout(sec) {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, &format!("Bootloader timeout set to {} seconds", sec));
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Error: {}\r\n", e)),
                        }
                    } else {
                        append_log(EDIT_LOG, "[!] Invalid timeout number. Please enter a valid integer.\r\n");
                    }
                }
                ID_BTN_BURN_USB | ID_MENU_BURN => {
                    let iso = get_text(EDIT_ISO);
                    let drive_raw = get_combobox_text(COMBO_DRIVE);
                    let drive = drive_raw.split_whitespace().next().unwrap_or("D:");
                    let fs_raw = get_combobox_text(COMBO_FS);
                    let fs = if fs_raw.contains("NTFS") { "NTFS" } else { "FAT32" };

                    if iso.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please browse or drop a bootable ISO image first.\r\n");
                    } else {
                        append_log(EDIT_LOG, &format!("[*] Authoring bootable media on {} from '{}' ({})\r\n", drive, iso.trim(), fs));
                        set_statusbar_text(STATUSBAR, &format!("Authoring bootable media on {}...", drive));
                        match core::create_bootable_usb(iso.trim(), drive, fs) {
                            Ok(msg) => {
                                append_log(EDIT_LOG, &format!("[✓] {}\r\n", msg));
                                set_statusbar_text(STATUSBAR, &format!("Successfully authored bootable drive on {}", drive));
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Media authoring error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Media authoring failed");
                            }
                        }
                    }
                }
                ID_BTN_REFRESH_DISKS | ID_MENU_REFRESH | IDM_VIEW_REFRESH => {
                    populate_bcd(hwnd);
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
                        "Ignite",
                        "1.0.0",
                        "Bootloader BCD Editor & Bootable USB Media Authoring Studio. Edit BCD boot menus, configure timeouts, and create bootable installation drives.",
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

unsafe fn populate_bcd(_hwnd: HWND) {
    clear_listview(LV_BCD);
    let rep = core::get_boot_report();
    append_log(EDIT_LOG, &format!("[*] Reading BCD store (Timeout: {}s, Default: {})...\r\n", rep.timeout_seconds, rep.default_entry));
    set_text(EDIT_TIMEOUT, &format!("{}", rep.timeout_seconds));

    for (idx, e) in rep.entries.iter().enumerate() {
        let row = add_listview_row(LV_BCD, idx as i32, &format!("{}", idx + 1));
        set_listview_subitem(LV_BCD, row, 1, &e.guid);
        set_listview_subitem(LV_BCD, row, 2, &e.description);
        set_listview_subitem(LV_BCD, row, 3, &e.device);
        set_listview_subitem(LV_BCD, row, 4, &e.path);
        set_listview_subitem(LV_BCD, row, 5, if e.is_default { "YES" } else { "NO" });
    }

    set_statusbar_text(STATUSBAR, &format!("BCD Entries: {} | Timeout: {}s | Available Drives: {}", rep.entries.len(), rep.timeout_seconds, rep.available_usb_disks.len()));
}
