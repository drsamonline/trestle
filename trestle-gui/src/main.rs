//! The launcher window.
//!
//! Twelve buttons, one per tool, that open that tool's own window; a Doctor
//! button that runs `trestle doctor` and prints what it says; and a log that
//! records what was launched.
//!
//! This is a launcher, not an embedder. Each tool keeps its own window and its
//! own process, so a crash in one does not take the rest down with it.
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

use common_ui::*;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const TOOLS: [(&str, &str); 12] = [
    ("vanish", "Storage cleaning on the Winapp2 rule set"),
    ("purge", "Telemetry off, sponsored apps out"),
    ("titan", "Tweaks, GodMode, power plans"),
    ("trim", "Working sets, standby list, dirty pages"),
    ("servant", "SFC, DISM, AppX, driver export"),
    ("uproot", "Installed software and uninstall residue"),
    ("ignite", "Boot configuration"),
    ("unveil", "Archives: identify, list, extract"),
    ("swift", "Copy, compare, sync, checksum"),
    ("sonar", "Subnet sweep and port probe"),
    ("frame", "Borderless windows, always on top"),
    ("medix", "Clinical reference tables"),
];

const ID_TOOL_BASE: usize = 101;
const ID_BTN_DOCTOR: usize = 201;
const ID_BTN_FOLDER: usize = 202;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn home() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("TRESTLE_GUI_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Trestle_Launcher_WindowClass");
        let title = to_wide("trestle - twelve tools");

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
            scale(80), scale(80), scale(880), scale(700),
            0, 0, 0, null_mut(),
        );

        if hwnd == 0 { return; }
        MAIN_HWND = hwnd;

        if test_mode {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }

        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);

        run_message_loop(hwnd);
    }
}

fn get_button_kind(id: usize) -> ButtonKind {
    match id {
        ID_BTN_DOCTOR => ButtonKind::Primary,
        ID_BTN_FOLDER => ButtonKind::Secondary,
        _ => ButtonKind::Secondary,
    }
}

/// Start a tool's own window. It runs as its own process.
unsafe fn open_tool(tool: &str) {
    let exe = home().join(format!("{}-gui.exe", tool));
    if !exe.exists() {
        append_log(EDIT_LOG, &format!("[!] {} is not beside this window. Nothing to open.\r\n", exe.display()));
        set_statusbar_text(STATUSBAR, "That tool is missing from this folder");
        return;
    }
    match Command::new(&exe).spawn() {
        Ok(_) => {
            append_log(EDIT_LOG, &format!("[>] opened {}\r\n", exe.file_name().unwrap().to_string_lossy()));
            set_statusbar_text(STATUSBAR, &format!("{} opened", tool));
        }
        Err(e) => {
            append_log(EDIT_LOG, &format!("[!] could not start {}: {}\r\n", exe.display(), e));
            set_statusbar_text(STATUSBAR, "Could not start that tool");
        }
    }
}

/// Run `trestle doctor` and show what it said. It is the same check the CLI
/// runs, so the two cannot disagree.
unsafe fn run_doctor() {
    let exe = home().join("trestle.exe");
    if !exe.exists() {
        append_log(EDIT_LOG, "[!] trestle.exe is not beside this window, so doctor cannot run.\r\n");
        return;
    }
    append_log(EDIT_LOG, "[*] trestle doctor\r\n");
    match Command::new(&exe).arg("doctor").output() {
        Ok(out) => {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                append_log(EDIT_LOG, &format!("    {}\r\n", line));
            }
            for line in String::from_utf8_lossy(&out.stderr).lines() {
                append_log(EDIT_LOG, &format!("    {}\r\n", line));
            }
            let ok = out.status.success();
            set_statusbar_text(STATUSBAR, if ok { "Doctor: nothing essential is missing" } else { "Doctor: something essential is missing" });
        }
        Err(e) => {
            append_log(EDIT_LOG, &format!("[!] could not run doctor: {}\r\n", e));
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            create_groupbox(hwnd, " The twelve tools ", 16, 70, 832, 250, theme.font_semibold);

            // Two columns of six.
            for (i, (name, job)) in TOOLS.iter().enumerate() {
                let col = i / 6;
                let row = i % 6;
                let x = 32 + (col as i32) * 408;
                let y = 96 + (row as i32) * 36;
                create_win10_button(hwnd, name, ID_TOOL_BASE + i, x, y, 96, 26);
                create_label(hwnd, job, x + 106, y + 4, 296, 20, theme.font_small);
            }

            create_groupbox(hwnd, " Checks ", 16, 328, 832, 56, theme.font_semibold);
            create_win10_button(hwnd, "Doctor", ID_BTN_DOCTOR, 32, 348, 110, 26);
            create_label(hwnd, "Reports what the tools need before one fails", 152, 352, 340, 20, theme.font_small);
            create_win10_button(hwnd, "Open Folder", ID_BTN_FOLDER, 712, 348, 120, 26);

            create_label(hwnd, "Activity:", 16, 394, 200, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 416, 832, 176, theme.font_mono);

            STATUSBAR = create_statusbar(hwnd, 601, "Ready | twelve tools | press Doctor to check this machine", theme.font_regular);

            append_log(EDIT_LOG, "[*] trestle launcher ready.\r\n");
            append_log(EDIT_LOG, "[*] Each button opens that tool's own window, in its own process.\r\n");
            append_log(EDIT_LOG, "[*] Press Doctor to see what is missing before a command fails on it.\r\n");
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            paint_header(
                hdc,
                rc.right - rc.left,
                "TRESTLE",
                "One window over twelve Windows maintenance tools",
                "LAUNCHER",
                theme.accent,
                theme,
            );
            EndPaint(hwnd, &ps);
            0
        }

        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            let ctl = lparam as HWND;
            if ctl == EDIT_LOG {
                SetBkColor(hdc, theme.log_bg);
                SetTextColor(hdc, theme.text);
                theme.log_bg_brush as LRESULT
            } else {
                SetBkColor(hdc, theme.bg);
                SetTextColor(hdc, theme.text);
                theme.bg_brush as LRESULT
            }
        }

        WM_DRAWITEM => {
            let dis = &*(lparam as *const DRAWITEMSTRUCT);
            draw_win10_button(dis, get_button_kind(dis.CtlID as usize), theme.font_regular);
            1
        }

        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as usize;

            if id >= ID_TOOL_BASE && id < ID_TOOL_BASE + TOOLS.len() {
                let name = TOOLS[id - ID_TOOL_BASE].0;
                open_tool(name);
                return 0;
            }

            match id {
                ID_BTN_DOCTOR => run_doctor(),
                ID_BTN_FOLDER => {
                    let dir = home();
                    let _ = Command::new("explorer.exe").arg(&dir).spawn();
                    append_log(EDIT_LOG, &format!("[>] opened {}\r\n", dir.display()));
                }
                _ => {}
            }
            0
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
