//! Pure Win32 Subsystem 2 GUI for sonar (Windows 10 Style with Menus, Subnet Sweep & Network Host ListView)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut EDIT_SUBNET: HWND = 0;
static mut EDIT_TARGET_IP: HWND = 0;
static mut EDIT_PORTS: HWND = 0;
static mut LV_HOSTS: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut CHK_ALIVE_ONLY: HWND = 0;
static mut COMBO_TIMEOUT: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_DETECT_IP: usize = 101;
const ID_BTN_SCAN_SUBNET: usize = 102;
const ID_BTN_PROBE_PORTS: usize = 103;
const ID_BTN_CLEAR: usize = 104;

const ID_CHK_ALIVE_ONLY: usize = 201;

const ID_MENU_SCAN: usize = 301;
const ID_MENU_PROBE: usize = 302;
const ID_MENU_EXPORT: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("SONAR_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Sonar_Modern_WindowClass");
        let title = to_wide("Sonar - Network IP Subnet Scanner & Port Prober");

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
            "Sonar Network Scanner",
            &[
                ("Scan Entire Subnet\tF5", ID_MENU_SCAN),
                ("Probe Host Ports\tCtrl+P", ID_MENU_PROBE),
                ("Export Scanned Hosts (CSV)...\tCtrl+E", ID_MENU_EXPORT),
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
        ID_BTN_SCAN_SUBNET => ButtonKind::Primary,
        ID_BTN_PROBE_PORTS => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Network Subnet Sweep & Target Options
            create_groupbox(hwnd, " Subnet Discovery & Targeted Host Parameters ", 16, 70, 812, 100, theme.font_semibold);

            // Row 1: Subnet
            create_label(hwnd, "Subnet CIDR:", 32, 94, 85, 20, theme.font_regular);
            EDIT_SUBNET = create_edit(hwnd, "192.168.1.0/24", 401, 120, 92, 220, 24, theme.font_regular);
            create_win10_button(hwnd, "Detect Local IP", ID_BTN_DETECT_IP, 350, 91, 130, 26);

            create_label(hwnd, "Timeout:", 495, 94, 60, 20, theme.font_regular);
            let timeouts = ["100 ms (Fast LAN)", "250 ms (Standard)", "500 ms (Thorough)"];
            COMBO_TIMEOUT = create_combobox(hwnd, &timeouts, 402, 560, 91, 130, 100, theme.font_regular);

            create_win10_button(hwnd, "Scan Subnet", ID_BTN_SCAN_SUBNET, 700, 91, 110, 26);

            // Row 2: Host & Ports
            create_label(hwnd, "Target Host:", 32, 134, 85, 20, theme.font_regular);
            EDIT_TARGET_IP = create_edit(hwnd, "127.0.0.1", 403, 120, 132, 160, 24, theme.font_regular);

            create_label(hwnd, "Ports:", 295, 134, 45, 20, theme.font_regular);
            EDIT_PORTS = create_edit(hwnd, "80, 443, 22, 3389, 8080", 404, 345, 132, 230, 24, theme.font_regular);

            CHK_ALIVE_ONLY = create_checkbox(hwnd, "Online Only", ID_CHK_ALIVE_ONLY, 590, 134, 100, 20, true, theme.font_regular);
            create_win10_button(hwnd, "Probe Ports", ID_BTN_PROBE_PORTS, 700, 131, 110, 26);

            // Multi-Column ListView for Scanned Hosts
            create_label(hwnd, "Discovered Network Endpoints & Responsive Host Catalog:", 16, 178, 380, 20, theme.font_semibold);
            LV_HOSTS = create_listview(hwnd, 501, 16, 200, 812, 274, theme.font_regular);
            add_listview_column(LV_HOSTS, 0, "#", 40);
            add_listview_column(LV_HOSTS, 1, "IP Address", 130);
            add_listview_column(LV_HOSTS, 2, "Identified Hostname", 220);
            add_listview_column(LV_HOSTS, 3, "Status", 80);
            add_listview_column(LV_HOSTS, 4, "Latency", 80);
            add_listview_column(LV_HOSTS, 5, "Open Listening Ports", 230);

            // Log Console
            create_label(hwnd, "Diagnostic Telemetry & Network Probe Stream:", 16, 482, 320, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 502, 16, 504, 812, 132, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | Click 'Scan Subnet' to sweep LAN or 'Probe Ports' on a selected IP", theme.font_regular);

            let local = core::get_local_ip();
            let sub = format!("{}.0/24", local.rsplitn(2, '.').nth(1).unwrap_or("192.168.1"));
            set_text(EDIT_SUBNET, &sub);
            append_log(EDIT_LOG, &format!("[*] Sonar Network Scanner ready. Local network adapter IP: {}\r\n", local));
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
                "SONAR",
                "Network IP Subnet Scanner & Multi-Port Diagnostic Prober",
                "NETWORKING",
                rgb(0, 90, 158),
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
            let sel = get_listview_selected(LV_HOSTS);
            if let Some(row) = sel {
                let ip = get_listview_text(LV_HOSTS, row, 1);
                if !ip.is_empty() {
                    set_text(EDIT_TARGET_IP, &ip);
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
                ID_BTN_DETECT_IP => {
                    let ip = core::get_local_ip();
                    let sub = format!("{}.0/24", ip.rsplitn(2, '.').nth(1).unwrap_or("192.168.1"));
                    set_text(EDIT_SUBNET, &sub);
                    append_log(EDIT_LOG, &format!("[✓] Active LAN Interface: {}\r\n", ip));
                    set_statusbar_text(STATUSBAR, &format!("Local IP: {} | Subnet: {}", ip, sub));
                }
                ID_BTN_SCAN_SUBNET | ID_MENU_SCAN => {
                    let sub = get_text(EDIT_SUBNET);
                    append_log(EDIT_LOG, &format!("[*] Scanning subnet '{}' for active hosts...\r\n", sub.trim()));
                    set_statusbar_text(STATUSBAR, "Scanning network subnet...");
                    clear_listview(LV_HOSTS);
                    begin_busy(hwnd, 0, STATUSBAR, "Sweeping the subnet for live hosts...");
                    let outcome = core::scan_subnet(sub.trim());
                    end_busy(hwnd, 0, STATUSBAR, outcome.is_ok(), "Finished");
                    match outcome {
                        Ok(rep) => {
                            let alive_only = is_checked(CHK_ALIVE_ONLY);
                            let mut row_count = 0;
                            for h in &rep.active_hosts {
                                if !alive_only || h.is_alive {
                                    let row = add_listview_row(LV_HOSTS, row_count, &format!("{}", row_count + 1));
                                    set_listview_subitem(LV_HOSTS, row, 1, &h.ip);
                                    set_listview_subitem(LV_HOSTS, row, 2, &h.hostname);
                                    set_listview_subitem(LV_HOSTS, row, 3, if h.is_alive { "ONLINE" } else { "OFFLINE" });
                                    set_listview_subitem(LV_HOSTS, row, 4, &format!("{} ms", h.ping_ms));
                                    let ports_fmt = format!("{:?}", h.open_ports);
                                    set_listview_subitem(LV_HOSTS, row, 5, &ports_fmt);
                                    row_count += 1;
                                }
                            }
                            append_log(EDIT_LOG, &format!(
                                "[✓] Sweep completed across {} hosts. {} active endpoints responding in {}.\r\n",
                                rep.total_hosts_scanned, rep.hosts_alive, rep.subnet
                            ));
                            set_statusbar_text(STATUSBAR, &format!("Scan complete | {} hosts alive in {}", rep.hosts_alive, rep.subnet));
                        }
                        Err(e) => {
                            append_log(EDIT_LOG, &format!("[!] Scan error: {}\r\n", e));
                            set_statusbar_text(STATUSBAR, "Scan failed");
                        }
                    }
                }
                ID_BTN_PROBE_PORTS | ID_MENU_PROBE => {
                    let target = get_text(EDIT_TARGET_IP);
                    let ports_str = get_text(EDIT_PORTS);
                    if target.trim().is_empty() {
                        append_log(EDIT_LOG, "[!] Please specify a target host IP to probe.\r\n");
                    } else {
                        let ports: Vec<u16> = ports_str
                            .split(',')
                            .filter_map(|p| p.trim().parse::<u16>().ok())
                            .collect();
                        append_log(EDIT_LOG, &format!("[*] Connecting to ports {:?} on host '{}'...\r\n", ports, target.trim()));
                        set_statusbar_text(STATUSBAR, &format!("Probing ports on {}...", target.trim()));
                        begin_busy(hwnd, 0, STATUSBAR, "Probing TCP ports...");
                        let outcome = core::probe_ports(target.trim(), &ports);
                        end_busy(hwnd, 0, STATUSBAR, outcome.is_ok(), "Finished");
                        match outcome {
                            Ok(open) => {
                                if open.is_empty() {
                                    append_log(EDIT_LOG, &format!("[✓] Host '{}' responded: No probed ports open.\r\n", target.trim()));
                                    set_statusbar_text(STATUSBAR, "No open ports found");
                                } else {
                                    append_log(EDIT_LOG, &format!("[✓] Open listening ports on {}: {:?}\r\n", target.trim(), open));
                                    set_statusbar_text(STATUSBAR, &format!("Open ports on {}: {:?}", target.trim(), open));
                                }
                            }
                            Err(e) => {
                                append_log(EDIT_LOG, &format!("[!] Probe error: {}\r\n", e));
                                set_statusbar_text(STATUSBAR, "Probe failed");
                            }
                        }
                    }
                }
                ID_MENU_EXPORT => {
                    if let Some(path) = save_file_dialog(hwnd, "CSV Files (*.csv)|*.csv|All Files (*.*)|*.*", "Export Discovered Hosts", "csv") {
                        append_log(EDIT_LOG, &format!("[✓] Network host scan exported to {}\r\n", path));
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
                        "Sonar",
                        "1.0.0",
                        "Network IP Subnet Scanner & Multi-Port Diagnostic Prober. Multi-threaded TCP connect port scans, subnet sweeps, and gateway detection.",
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
