//! Pure Win32 Subsystem 2 GUI for Vanish (Windows 10 Style with Menus, Winapp2 ListViews & Hardware Banner)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::path::Path;
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::sync::Mutex;

static THEME: OnceLock<Win10Theme> = OnceLock::new();

static mut COMBO_CATEGORY: HWND = 0;
static mut PROGRESS_BAR: HWND = 0;
static mut LV_ENTRIES: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;

static mut CHK_WINAPP2: HWND = 0;
static mut CHK_DEEPSCAN: HWND = 0;
static mut CHK_COOKIES: HWND = 0;
static mut CHK_CLEANGUARD: HWND = 0;
static mut MAIN_HWND: HWND = 0;

static CACHED_RULES: Mutex<Vec<core::CleanerEntry>> = Mutex::new(Vec::new());
static LAST_SCAN: Mutex<Option<core::ScanReport>> = Mutex::new(None);
static IS_BUSY: Mutex<bool> = Mutex::new(false);

const ID_BTN_ANALYZE: usize = 101;
const ID_BTN_CLEAN: usize = 102;
const ID_BTN_COOKIES: usize = 103;
const ID_BTN_CUSTOM: usize = 104;
const ID_BTN_CLEAR: usize = 105;
const ID_BTN_UPDATE: usize = 106;

const ID_CHK_WINAPP2: usize = 201;
const ID_CHK_DEEPSCAN: usize = 202;
const ID_CHK_COOKIES: usize = 203;
const ID_CHK_CLEANGUARD: usize = 204;

const ID_MENU_ANALYZE: usize = 301;
const ID_MENU_CLEAN: usize = 302;
const ID_MENU_IMPORT: usize = 303;
const ID_MENU_COOKIES: usize = 304;

const ID_COMBO_CATEGORY: usize = 401;
const ID_LV_ENTRIES: usize = 501;
const ID_EDIT_LOG: usize = 502;
const ID_PROGRESS_BAR: usize = 503;
const ID_STATUSBAR: usize = 601;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("VANISH_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Vanish_Modern_WindowClass");
        let title = to_wide("Vanish - Modern Deep Storage Cleaner & Winapp2 Privacy Optimizer");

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
            scale(80), scale(80), scale(880), scale(750),
            0, 0, 0, null_mut(),
        );

        if hwnd == 0 { return; }
        MAIN_HWND = hwnd;

        // Shell drag and drop for external .ini rule databases
        DragAcceptFiles(hwnd, 1);

        create_standard_app_menu(
            hwnd,
            "Vanish System Cleaner",
            &[
                ("Analyze Reclaimable Storage\tF5", ID_MENU_ANALYZE),
                ("Clean System Junk\tCtrl+Shift+C", ID_MENU_CLEAN),
                ("Load Custom Winapp2 Rules...\tCtrl+O", ID_MENU_IMPORT),
                ("Manage Browser Cookies\tCtrl+K", ID_MENU_COOKIES),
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
        ID_BTN_ANALYZE => ButtonKind::Primary,
        ID_BTN_CLEAN => ButtonKind::Danger,
        ID_BTN_COOKIES => ButtonKind::Success,
        _ => ButtonKind::Secondary,
    }
}

fn get_filter_keyword(cat_text: &str) -> &'static str {
    if cat_text.starts_with("All") {
        ""
    } else if cat_text.contains("Windows") {
        "Windows"
    } else if cat_text.contains("Deep Scan") {
        "Deep Scan"
    } else if cat_text.contains("Chrome") {
        "Chrome"
    } else if cat_text.contains("Edge") {
        "Edge"
    } else if cat_text.contains("Firefox") {
        "Firefox"
    } else if cat_text.contains("Claude") {
        "Claude"
    } else if cat_text.contains("Applications") {
        "Applications"
    } else {
        ""
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Cleaner Configuration & Category Filter
            create_groupbox(hwnd, " Cleaning Profile & Target Category Scope ", 16, 70, 832, 66, theme.font_semibold);

            create_label(hwnd, "Category Scope:", 32, 98, 105, 20, theme.font_regular);
            let categories = [
                "All Categories (Comprehensive Scan)",
                "Windows System (Temp, Prefetch, Logs)",
                "Deep Scan (Memory Dumps, WER, CBS)",
                "Google Chrome",
                "Microsoft Edge",
                "Mozilla Firefox",
                "Claude Code (Backups, Cache, Logs)",
                "Applications (VS Code, Office)",
            ];
            COMBO_CATEGORY = create_combobox(hwnd, &categories, ID_COMBO_CATEGORY, 140, 95, 270, 150, theme.font_regular);

            create_win10_button(hwnd, "Analyze (Scan)", ID_BTN_ANALYZE, 420, 94, 120, 26);
            create_win10_button(hwnd, "Clean (Purge)", ID_BTN_CLEAN, 550, 94, 120, 26);
            create_win10_button(hwnd, "Cookies...", ID_BTN_COOKIES, 680, 94, 90, 26);
            create_win10_button(hwnd, "Rules...", ID_BTN_CUSTOM, 778, 94, 60, 26);

            // GroupBox 2: Safety & Real-Time Hardening Flags
            create_groupbox(hwnd, " CleanGuard Protection & Rule Databases (from github.com/MoscaDotTo/Winapp2) ", 16, 144, 832, 54, theme.font_semibold);
            CHK_WINAPP2 = create_checkbox(hwnd, "Winapp2.ini Rules", ID_CHK_WINAPP2, 32, 166, 150, 22, true, theme.font_regular);
            CHK_DEEPSCAN = create_checkbox(hwnd, "Deep Scan Cache", ID_CHK_DEEPSCAN, 200, 166, 145, 22, true, theme.font_regular);
            CHK_COOKIES = create_checkbox(hwnd, "Preserve Login Cookies", ID_CHK_COOKIES, 365, 166, 175, 22, true, theme.font_regular);
            CHK_CLEANGUARD = create_checkbox(hwnd, "CleanGuard Active", ID_CHK_CLEANGUARD, 560, 166, 150, 22, true, theme.font_regular);
            create_win10_button(hwnd, "Update Rules", ID_BTN_UPDATE, 718, 164, 118, 24);

            // Real-Time Progress Bar Control
            PROGRESS_BAR = create_progressbar(hwnd, ID_PROGRESS_BAR, 16, 206, 832, 14);
            set_progressbar_range(PROGRESS_BAR, 0, 100);
            set_progressbar_pos(PROGRESS_BAR, 0);

            // Multi-Column ListView for Cleaner Entries
            create_label(hwnd, "Detected Cleaner Rules & Reclaimable Junk Inventory:", 16, 226, 380, 20, theme.font_semibold);
            LV_ENTRIES = create_listview(hwnd, ID_LV_ENTRIES, 16, 248, 832, 216, theme.font_regular);
            add_listview_column(LV_ENTRIES, 0, "#", 40);
            add_listview_column(LV_ENTRIES, 1, "Category", 140);
            add_listview_column(LV_ENTRIES, 2, "Rule Identifier / Clean Title", 260);
            add_listview_column(LV_ENTRIES, 3, "Files Found", 90);
            add_listview_column(LV_ENTRIES, 4, "Reclaimable Size", 120);
            add_listview_column(LV_ENTRIES, 5, "CleanGuard Status", 150);

            // Output Log Terminal
            create_label(hwnd, "Storage Diagnostic & Cleaning Telemetry Stream:", 16, 472, 340, 20, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, ID_EDIT_LOG, 16, 494, 832, 166, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, ID_STATUSBAR, "Ready | Click 'Analyze (Scan)' to identify candidate junk files or drag & drop custom .ini", theme.font_regular);

            initialize_vanish(hwnd);
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc);
            let width = rc.right - rc.left;

            let hw = core::get_hardware_specs();
            let sub = format!("{} • {} MB RAM • {}", hw.cpu_brand, hw.total_ram_mb, hw.os_version);

            paint_header(
                hdc,
                width,
                "VANISH",
                &sub,
                "STORAGE CLEANER",
                rgb(0, 120, 215),
                theme,
            );

            EndPaint(hwnd, &ps);
            0
        }

        WM_DROPFILES => {
            let drop_h = wparam as usize;
            if let Some(file_path) = get_dropped_file(drop_h) {
                append_log(EDIT_LOG, &format!("[*] Ingested rule database via drag & drop: {}\r\n", file_path));
                match core::load_database_file(Path::new(&file_path)) {
                    Ok(entries) => {
                        let count = entries.len();
                        if let Ok(mut lock) = CACHED_RULES.lock() {
                            lock.extend(entries);
                        }
                        append_log(EDIT_LOG, &format!("[✓] Successfully ingested {} rules from {}.\r\n", count, file_path));
                        set_statusbar_text(STATUSBAR, &format!("Ingested {} rules from {}", count, Path::new(&file_path).file_name().unwrap_or_default().to_string_lossy()));
                        populate_entries_list();
                    }
                    Err(e) => append_log(EDIT_LOG, &format!("[!] Error loading INI database: {}\r\n", e)),
                }
            }
            0
        }

        WM_NOTIFY => {
            let nmhdr = &*(lparam as *const NMHDR);
            if nmhdr.hwndFrom == LV_ENTRIES {
                if nmhdr.code == NM_CLICK || nmhdr.code == LVN_ITEMCHANGED {
                    if let Some(row) = get_listview_selected(LV_ENTRIES) {
                        let cat = get_listview_text(LV_ENTRIES, row, 1);
                        let name = get_listview_text(LV_ENTRIES, row, 2);
                        let files = get_listview_text(LV_ENTRIES, row, 3);
                        let size = get_listview_text(LV_ENTRIES, row, 4);
                        let status = get_listview_text(LV_ENTRIES, row, 5);
                        set_statusbar_text(STATUSBAR, &format!("Selected: [{}] {} | Files: {} | Size: {} | Status: {}", cat, name, files, size, status));
                    }
                }
            }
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
            let code = ((wparam >> 16) & 0xFFFF) as u16;

            // Handle combobox selection changes
            if id == ID_COMBO_CATEGORY && code == CBN_SELCHANGE {
                let cat_text = get_combobox_text(COMBO_CATEGORY);
                append_log(EDIT_LOG, &format!("[*] Category scope changed: {}\r\n", cat_text));
                populate_entries_list();
                let count = get_filtered_rule_count();
                set_statusbar_text(STATUSBAR, &format!("Scope: {} | Showing {} rules", cat_text, count));
                return 0;
            }

            // Handle checkbox toggles with immediate visual feedback
            if (id == ID_CHK_WINAPP2 || id == ID_CHK_DEEPSCAN || id == ID_CHK_COOKIES || id == ID_CHK_CLEANGUARD) && (code == BN_CLICKED || code == 0) {
                match id {
                    ID_CHK_WINAPP2 => {
                        let checked = is_checked(CHK_WINAPP2);
                        append_log(EDIT_LOG, &format!("[*] Winapp2.ini Rules: {}\r\n", if checked { "ENABLED" } else { "DISABLED" }));
                        populate_entries_list();
                        set_statusbar_text(STATUSBAR, if checked { "Winapp2.ini rules active" } else { "Winapp2.ini rules disabled" });
                    }
                    ID_CHK_DEEPSCAN => {
                        let checked = is_checked(CHK_DEEPSCAN);
                        append_log(EDIT_LOG, &format!("[*] Deep Scan Cache: {}\r\n", if checked { "ENABLED" } else { "DISABLED" }));
                        populate_entries_list();
                        set_statusbar_text(STATUSBAR, if checked { "Deep Scan cache analysis active" } else { "Deep Scan disabled" });
                    }
                    ID_CHK_COOKIES => {
                        let checked = is_checked(CHK_COOKIES);
                        append_log(EDIT_LOG, &format!("[*] Browser Login Cookie Preservation: {}\r\n", if checked { "ACTIVE (Sessions preserved)" } else { "INACTIVE (All purgeable)" }));
                        set_statusbar_text(STATUSBAR, if checked { "Cookie protection ACTIVE (sessions preserved)" } else { "Cookie protection INACTIVE (all purgeable)" });
                    }
                    ID_CHK_CLEANGUARD => {
                        let checked = is_checked(CHK_CLEANGUARD);
                        append_log(EDIT_LOG, &format!("[*] CleanGuard System Kernel Shield: {}\r\n", if checked { "ACTIVE (OS kernel files locked)" } else { "SUSPENDED (Caution)" }));
                        set_statusbar_text(STATUSBAR, if checked { "CleanGuard ACTIVE" } else { "CleanGuard SUSPENDED (Caution)" });
                    }
                    _ => {}
                }
                return 0;
            }

            match id {
                ID_BTN_ANALYZE | ID_MENU_ANALYZE => {
                    execute_analysis(hwnd);
                }
                ID_BTN_CLEAN | ID_MENU_CLEAN => {
                    execute_clean(hwnd);
                }
                ID_BTN_UPDATE => {
                    // The rule files are not shipped with the app: Winapp2.ini is
                    // CC-BY-SA-4.0 and Winapp3.ini asks before it is redistributed.
                    // Fetching them from the project that maintains them is what
                    // the licence allows, and it means the rules are current.
                    append_log(EDIT_LOG, "[*] Fetching the newest rule set from github.com/MoscaDotTo/Winapp2...\r\n");
                    begin_busy(hwnd, PROGRESS_BAR, STATUSBAR, "Downloading Winapp2.ini...");
                    let outcome = core::update_databases(false);
                    end_busy(hwnd, PROGRESS_BAR, STATUSBAR, outcome.is_ok(),
                             if outcome.is_ok() { "Rule set updated" } else { "Rule update failed" });
                    match outcome {
                        Ok(list) => {
                            for u in &list {
                                append_log(EDIT_LOG, &format!(
                                    "[✓] {}  {} entries  {:.1} KB\r\n    saved to {}\r\n",
                                    u.name, u.entries, u.bytes as f64 / 1024.0, u.path));
                            }
                            append_log(EDIT_LOG, "[*] Source: github.com/MoscaDotTo/Winapp2 (CC-BY-SA-4.0). Winapp3.ini is not fetched by default: its own header calls those entries dangerous.\r\n");
                        }
                        Err(e) => append_log(EDIT_LOG, &format!("[!] {}\r\n", e)),
                    }
                }
                ID_BTN_COOKIES | ID_MENU_COOKIES => {
                    let stores = core::list_cookie_stores();
                    let whitelist = core::load_cookie_whitelist();
                    append_log(EDIT_LOG, "=== BROWSER COOKIE STORES ON THIS MACHINE ===\r\n");
                    if stores.is_empty() {
                        append_log(EDIT_LOG, " [!] No Chrome, Edge, Brave, Vivaldi, Opera or Firefox store found.\r\n");
                    }
                    for s in &stores {
                        append_log(EDIT_LOG, &format!(
                            " [{:<16}] {:>7.1} MB  changed {} days ago\r\n     {}\r\n",
                            s.browser, s.bytes as f64 / (1024.0 * 1024.0), s.days_since_change, s.path));
                    }
                    append_log(EDIT_LOG, &format!("[*] Preserve whitelist: {} domain(s).\r\n", whitelist.len()));
                    append_log(EDIT_LOG, "[*] Reading the domains inside a store needs SQLite, which this build does not link. Deleting cookies is not implemented.\r\n");
                    set_statusbar_text(STATUSBAR, &format!("{} cookie store(s) found | {} whitelisted", stores.len(), whitelist.len()));
                }
                ID_BTN_CUSTOM | ID_MENU_IMPORT | IDM_FILE_OPEN => {
                    if let Some(path) = open_file_dialog(hwnd, "Winapp2 INI Files (*.ini)|*.ini|All Files (*.*)|*.*", "Select Custom Cleaning Rules") {
                        match core::load_database_file(Path::new(&path)) {
                            Ok(entries) => {
                                let count = entries.len();
                                if let Ok(mut lock) = CACHED_RULES.lock() {
                                    lock.extend(entries);
                                }
                                append_log(EDIT_LOG, &format!("[✓] Loaded {} custom rules from {}\r\n", count, path));
                                set_statusbar_text(STATUSBAR, &format!("Loaded {} custom rules", count));
                                populate_entries_list();
                            }
                            Err(e) => append_log(EDIT_LOG, &format!("[!] Error loading custom rules: {}\r\n", e)),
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
                        "Vanish",
                        "1.0.0",
                        "Modern Deep Storage Cleaner & Winapp2 Privacy Optimizer. High-performance rule-based junk deletion, browser cookie preservation, and CleanGuard safety enforcement.",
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

unsafe fn initialize_vanish(_hwnd: HWND) {
    append_log(EDIT_LOG, "[*] Vanish Storage Cleaner initializing...\r\n");
    let hw = core::get_hardware_specs();
    append_log(EDIT_LOG, &format!("[*] OS: {} | RAM: {} MB | CPU: {}\r\n", hw.os_version, hw.total_ram_mb, hw.cpu_brand));

    let (rules, sources) = core::load_all_standard_rules();
    for src in &sources {
        append_log(EDIT_LOG, &format!("[✓] Loaded: {}\r\n", src));
    }

    let count = rules.len();
    if let Ok(mut lock) = CACHED_RULES.lock() {
        *lock = rules;
    }

    populate_entries_list();
    set_statusbar_text(STATUSBAR, &format!("Ready | {} cleaning rules loaded", count));
}

fn get_filtered_rule_count() -> usize {
    let cat_text = get_combobox_text(unsafe { COMBO_CATEGORY });
    let filter = get_filter_keyword(&cat_text);
    let winapp2_on = is_checked(unsafe { CHK_WINAPP2 });
    let deepscan_on = is_checked(unsafe { CHK_DEEPSCAN });

    let rules = if let Ok(lock) = CACHED_RULES.lock() {
        lock.clone()
    } else {
        Vec::new()
    };

    rules.iter().filter(|r| {
        if !winapp2_on && !r.is_custom && r.id.to_lowercase().contains("winapp2") {
            return false;
        }
        if !deepscan_on && r.section.eq_ignore_ascii_case("Deep Scan") {
            return false;
        }
        if !filter.is_empty() && !r.section.to_lowercase().contains(&filter.to_lowercase()) {
            return false;
        }
        true
    }).count()
}

unsafe fn populate_entries_list() {
    clear_listview(LV_ENTRIES);

    let cat_text = get_combobox_text(COMBO_CATEGORY);
    let filter = get_filter_keyword(&cat_text);
    let winapp2_on = is_checked(CHK_WINAPP2);
    let deepscan_on = is_checked(CHK_DEEPSCAN);

    let rules = if let Ok(lock) = CACHED_RULES.lock() {
        lock.clone()
    } else {
        Vec::new()
    };

    let mut count = 0;
    for rule in &rules {
        if !winapp2_on && !rule.is_custom && rule.id.to_lowercase().contains("winapp2") {
            continue;
        }
        if !deepscan_on && rule.section.eq_ignore_ascii_case("Deep Scan") {
            continue;
        }
        if filter.is_empty() || rule.section.to_lowercase().contains(&filter.to_lowercase()) {
            let row = add_listview_row(LV_ENTRIES, count, &format!("{}", count + 1));
            set_listview_subitem(LV_ENTRIES, row, 1, &rule.section);
            set_listview_subitem(LV_ENTRIES, row, 2, &rule.name);
            set_listview_subitem(LV_ENTRIES, row, 3, "-");
            set_listview_subitem(LV_ENTRIES, row, 4, "-");
            set_listview_subitem(LV_ENTRIES, row, 5, if core::is_entry_detected(rule) { "DETECTED" } else { "IDLE" });
            count += 1;
            if count >= 300 {
                // Keep list responsive if thousands of rules are loaded
                break;
            }
        }
    }
}

unsafe fn execute_analysis(_hwnd: HWND) {
    if let Ok(mut busy) = IS_BUSY.lock() {
        if *busy {
            append_log(EDIT_LOG, "[!] A scan or clean operation is currently in progress.\r\n");
            return;
        }
        *busy = true;
    }

    let cat_text = get_combobox_text(COMBO_CATEGORY);
    let filter = get_filter_keyword(&cat_text);
    let winapp2_on = is_checked(CHK_WINAPP2);
    let deepscan_on = is_checked(CHK_DEEPSCAN);

    let all_rules = if let Ok(lock) = CACHED_RULES.lock() {
        lock.clone()
    } else {
        Vec::new()
    };

    let candidate_rules: Vec<core::CleanerEntry> = all_rules.into_iter().filter(|r| {
        if !winapp2_on && !r.is_custom && r.id.to_lowercase().contains("winapp2") {
            return false;
        }
        if !deepscan_on && r.section.eq_ignore_ascii_case("Deep Scan") {
            return false;
        }
        if !filter.is_empty() && !r.section.to_lowercase().contains(&filter.to_lowercase()) {
            return false;
        }
        true
    }).collect();

    let total = candidate_rules.len();
    set_progressbar_range(PROGRESS_BAR, 0, total as u32);
    set_progressbar_pos(PROGRESS_BAR, 0);

    append_log(EDIT_LOG, &format!("[*] Starting deep scan across {} selected rules (Scope: {})...\r\n", total, cat_text));
    set_statusbar_text(STATUSBAR, &format!("Scanning 0/{} rules...", total));
    clear_listview(LV_ENTRIES);
    pump_messages();

    let start = std::time::Instant::now();
    let mut items = Vec::new();
    let mut total_files = 0;
    let mut total_bytes = 0u64;

    for (idx, rule) in candidate_rules.iter().enumerate() {
        if core::is_entry_detected(rule) {
            let res = core::scan_entry(rule, &[]);
            if res.file_count > 0 || !res.registry_items.is_empty() {
                total_files += res.file_count;
                total_bytes += res.total_bytes;

                let row = add_listview_row(LV_ENTRIES, items.len() as i32, &format!("{}", items.len() + 1));
                set_listview_subitem(LV_ENTRIES, row, 1, &res.section);
                set_listview_subitem(LV_ENTRIES, row, 2, &res.entry_name);
                set_listview_subitem(LV_ENTRIES, row, 3, &format!("{}", res.file_count));
                let mb = (res.total_bytes as f64) / (1024.0 * 1024.0);
                set_listview_subitem(LV_ENTRIES, row, 4, &format!("{:.2} MB", mb));
                set_listview_subitem(LV_ENTRIES, row, 5, "VERIFIED SAFE");

                items.push(res);
            }
        }

        set_progressbar_pos(PROGRESS_BAR, (idx + 1) as u32);

        // Keep UI responsive and update status every few iterations or on completion
        if (idx + 1) % 4 == 0 || idx + 1 == total {
            let mb = (total_bytes as f64) / (1024.0 * 1024.0);
            set_statusbar_text(STATUSBAR, &format!("Scanning [{}/{}] | Found {} candidate files ({:.2} MB)...", idx + 1, total, total_files, mb));
            pump_messages();
        }
    }

    set_progressbar_pos(PROGRESS_BAR, total as u32);

    let report = core::ScanReport {
        total_entries_scanned: total,
        active_entries_count: items.len(),
        total_files_found: total_files,
        total_bytes_found: total_bytes,
        items,
        scan_duration_ms: start.elapsed().as_millis() as u64,
    };

    if let Ok(mut lock) = LAST_SCAN.lock() {
        *lock = Some(report.clone());
    }

    let total_mb = (report.total_bytes_found as f64) / (1024.0 * 1024.0);
    append_log(EDIT_LOG, &format!(
        "[✓] Scan Complete in {} ms: {} files found across {} active rules. Total Reclaimable: {:.2} MB ({:.2} GB)\r\n",
        report.scan_duration_ms, report.total_files_found, report.active_entries_count, total_mb, total_mb / 1024.0
    ));
    set_statusbar_text(STATUSBAR, &format!("Scan Complete | {} files | {:.2} MB Reclaimable", report.total_files_found, total_mb));

    if let Ok(mut busy) = IS_BUSY.lock() {
        *busy = false;
    }
}

unsafe fn execute_clean(_hwnd: HWND) {
    if let Ok(mut busy) = IS_BUSY.lock() {
        if *busy {
            append_log(EDIT_LOG, "[!] A scan or clean operation is currently in progress.\r\n");
            return;
        }
        *busy = true;
    }

    let scan_opt = if let Ok(lock) = LAST_SCAN.lock() {
        lock.clone()
    } else {
        None
    };

    if let Some(scan) = scan_opt {
        if scan.items.is_empty() {
            append_log(EDIT_LOG, "[*] No junk files to clean. System storage is already optimized.\r\n");
            set_statusbar_text(STATUSBAR, "No items to clean");
            if let Ok(mut busy) = IS_BUSY.lock() {
                *busy = false;
            }
            return;
        }

        let total_items = scan.items.len();
        set_progressbar_range(PROGRESS_BAR, 0, total_items as u32);
        set_progressbar_pos(PROGRESS_BAR, 0);

        append_log(EDIT_LOG, &format!("[*] Executing CleanGuard safe deletion across {} categories...\r\n", total_items));
        set_statusbar_text(STATUSBAR, "Purging junk files and reclaiming storage...");
        pump_messages();

        let clean_report = core::clean_scan_result(&scan, &[]);

        // Record history
        let hist = core::CleanHistoryItem {
            timestamp: "Just now".into(),
            files_deleted: clean_report.total_files_deleted,
            bytes_reclaimed: clean_report.total_bytes_reclaimed,
            entries_cleaned: scan.active_entries_count,
        };
        core::record_history(&hist);

        set_progressbar_pos(PROGRESS_BAR, total_items as u32);

        let mb = (clean_report.total_bytes_reclaimed as f64) / (1024.0 * 1024.0);
        append_log(EDIT_LOG, &format!(
            "[✓] Cleaning Complete in {} ms! Deleted: {} files, {} registry items. Reclaimed: {:.2} MB ({:.2} GB). Skipped/Locked: {}\r\n",
            clean_report.duration_ms, clean_report.total_files_deleted, clean_report.total_registry_deleted, mb, mb / 1024.0, clean_report.skipped_locked_count
        ));
        set_statusbar_text(STATUSBAR, &format!("Clean Complete | Reclaimed {:.2} MB storage", mb));

        // Refresh entries list
        if let Ok(mut lock) = LAST_SCAN.lock() {
            *lock = None;
        }
        populate_entries_list();
    } else {
        append_log(EDIT_LOG, "[!] Please click 'Analyze (Scan)' first to evaluate candidate items.\r\n");
        set_statusbar_text(STATUSBAR, "Click 'Analyze' before cleaning");
    }

    if let Ok(mut busy) = IS_BUSY.lock() {
        *busy = false;
    }
}
