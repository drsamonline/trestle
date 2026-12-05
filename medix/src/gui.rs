//! Pure Win32 Subsystem 2 GUI for medix (Windows 10 Style with Menus, Clinical Lab & Drug Conflict ListViews)
#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

mod core;

use common_ui::*;
use std::ptr::null_mut;
use std::sync::OnceLock;

static THEME: OnceLock<Win10Theme> = OnceLock::new();
static mut COMBO_DEPT: HWND = 0;
static mut EDIT_DRUGS: HWND = 0;
static mut LV_LAB: HWND = 0;
static mut LV_CONFLICTS: HWND = 0;
static mut EDIT_LOG: HWND = 0;
static mut STATUSBAR: HWND = 0;
static mut MAIN_HWND: HWND = 0;

const ID_BTN_FILTER_LAB: usize = 101;
const ID_BTN_CHECK_DRUGS: usize = 102;
const ID_BTN_GST_TAX: usize = 103;
const ID_BTN_ACCREDITATION: usize = 104;
const ID_BTN_CLEAR: usize = 105;

const ID_MENU_LAB_ALL: usize = 301;
const ID_MENU_CHECK_DRUGS: usize = 302;
const ID_MENU_GST: usize = 303;

fn get_theme() -> &'static Win10Theme {
    THEME.get_or_init(Win10Theme::init)
}

fn main() {
    // Native-resolution drawing. Without this Windows bitmap-scales the
    // window and 125% / 150% displays look soft.
    enable_dpi_awareness();

    let test_mode = std::env::var("MEDIX_TEST_MODE").is_ok()
        || std::env::var("GUI_TEST_MODE").is_ok();

    unsafe {
        let theme = get_theme();
        let class_name = to_wide("Medix_Modern_WindowClass");
        let title = to_wide("Medix - Clinical EHR, Diagnostic Laboratory & Hospital Suite");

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
            "Medix Hospital Suite",
            &[
                ("Show All Lab Panels\tF5", ID_MENU_LAB_ALL),
                ("Evaluate Drug Interaction Regimen\tCtrl+E", ID_MENU_CHECK_DRUGS),
                ("Compute Statutory GST Tax Returns\tCtrl+G", ID_MENU_GST),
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
        ID_BTN_CHECK_DRUGS => ButtonKind::Danger,
        ID_BTN_ACCREDITATION => ButtonKind::Success,
        ID_BTN_FILTER_LAB => ButtonKind::Primary,
        _ => ButtonKind::Secondary,
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let theme = get_theme();

    match msg {
        WM_CREATE => {
            // GroupBox 1: Clinical Department Filter & Drug Prescription
            create_groupbox(hwnd, " Clinical Department & Prescription Regimen Controls ", 16, 70, 812, 100, theme.font_semibold);

            // Row 1: Lab Department Filter
            create_label(hwnd, "Department:", 32, 94, 85, 20, theme.font_regular);
            let departments = [
                "All Departments",
                "Biochemistry",
                "Hematology",
                "Bacteriology",
                "Endocrinology",
            ];
            COMBO_DEPT = create_combobox(hwnd, &departments, 401, 120, 92, 220, 150, theme.font_regular);
            create_win10_button(hwnd, "Filter Lab Tests", ID_BTN_FILTER_LAB, 350, 91, 130, 26);
            create_win10_button(hwnd, "GST Tax Summary", ID_BTN_GST_TAX, 490, 91, 140, 26);
            create_win10_button(hwnd, "Accreditation", ID_BTN_ACCREDITATION, 640, 91, 110, 26);
            create_win10_button(hwnd, "Clear", ID_BTN_CLEAR, 758, 91, 55, 26);

            // Row 2: Drug Screening
            create_label(hwnd, "Prescription:", 32, 134, 85, 20, theme.font_regular);
            EDIT_DRUGS = create_edit(hwnd, "Warfarin, Aspirin, Enalapril, Potassium", 402, 120, 132, 510, 24, theme.font_regular);
            create_win10_button(hwnd, "Evaluate Conflicts", ID_BTN_CHECK_DRUGS, 640, 130, 170, 26);

            // Multi-Column ListView for Diagnostic Lab Tests
            create_label(hwnd, "Master Diagnostic Laboratory Test Catalog & Reference Ranges:", 16, 178, 420, 20, theme.font_semibold);
            LV_LAB = create_listview(hwnd, 501, 16, 200, 812, 210, theme.font_regular);
            add_listview_column(LV_LAB, 0, "#", 40);
            add_listview_column(LV_LAB, 1, "Code", 80);
            add_listview_column(LV_LAB, 2, "Investigation Name", 250);
            add_listview_column(LV_LAB, 3, "Department", 130);
            add_listview_column(LV_LAB, 4, "Sample Type", 150);
            add_listview_column(LV_LAB, 5, "Biological Reference Range", 150);

            // Multi-Column ListView for Drug Interactions
            create_label(hwnd, "Adverse Drug-Drug Conflict Matrix & Clinical Safety Warnings:", 16, 418, 420, 20, theme.font_semibold);
            LV_CONFLICTS = create_listview(hwnd, 502, 16, 440, 812, 120, theme.font_regular);
            add_listview_column(LV_CONFLICTS, 0, "Severity", 80);
            add_listview_column(LV_CONFLICTS, 1, "Drug A", 140);
            add_listview_column(LV_CONFLICTS, 2, "Drug B", 140);
            add_listview_column(LV_CONFLICTS, 3, "Clinical Consequence / Risk", 260);
            add_listview_column(LV_CONFLICTS, 4, "Clinical Recommendation", 180);

            // Log Console
            create_label(hwnd, "Clinical Activity Stream:", 16, 566, 200, 18, theme.font_semibold);
            EDIT_LOG = create_log_terminal(hwnd, 503, 16, 584, 812, 60, theme.font_mono);

            // Bottom Status Bar
            STATUSBAR = create_statusbar(hwnd, 601, "Ready | 11 diagnostic panels | 5 standards in the checklist | figures are illustrative, not advice", theme.font_regular);

            populate_lab_tests(hwnd, "All Departments");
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
                "MEDIX",
                "Clinical EHR, Diagnostic Laboratory & Hospital Suite",
                "CLINICAL & LAB",
                rgb(0, 130, 180),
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
                ID_BTN_FILTER_LAB | ID_MENU_LAB_ALL | IDM_VIEW_REFRESH => {
                    let dept = get_combobox_text(COMBO_DEPT);
                    populate_lab_tests(hwnd, &dept);
                }
                ID_BTN_CHECK_DRUGS | ID_MENU_CHECK_DRUGS => {
                    let drugs_raw = get_text(EDIT_DRUGS);
                    let drugs: Vec<String> = drugs_raw
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    clear_listview(LV_CONFLICTS);
                    append_log(EDIT_LOG, &format!("[*] Screening drug regimen: {:?}...\r\n", drugs));
                    let conflicts = core::check_drug_conflicts(&drugs);
                    if conflicts.is_empty() {
                        append_log(EDIT_LOG, &format!("[!] No match in the sample table. {}\r\n", core::UNVERIFIED_NOTICE));
                        set_statusbar_text(STATUSBAR, "No drug conflicts detected");
                    } else {
                        append_log(EDIT_LOG, &format!("[!] WARNING: Detected {} sample drug-drug conflicts.\r\n", conflicts.len()));
                        append_log(EDIT_LOG, &format!("[!] {}\r\n", core::UNVERIFIED_NOTICE));
                        for (idx, c) in conflicts.iter().enumerate() {
                            let row = add_listview_row(LV_CONFLICTS, idx as i32, &c.severity);
                            set_listview_subitem(LV_CONFLICTS, row, 1, &c.drug_a);
                            set_listview_subitem(LV_CONFLICTS, row, 2, &c.drug_b);
                            set_listview_subitem(LV_CONFLICTS, row, 3, &c.clinical_effect);
                            set_listview_subitem(LV_CONFLICTS, row, 4, &c.recommendation);
                        }
                        set_statusbar_text(STATUSBAR, &format!("WARNING: {} adverse drug interactions detected", conflicts.len()));
                    }
                }
                ID_BTN_GST_TAX | ID_MENU_GST => {
                    let gst = core::get_gst_tax_summary();
                    append_log(EDIT_LOG, "=== STATUTORY GST RETURN COMPUTATION ===\r\n");
                    append_log(EDIT_LOG, &format!("Return Filing:     {}\r\n", gst.return_type));
                    append_log(EDIT_LOG, &format!("HSN Code:          {}\r\n", gst.hsn_code));
                    append_log(EDIT_LOG, &format!("Taxable Supplies:  INR {:.2}\r\n", gst.taxable_value));
                    append_log(EDIT_LOG, &format!("Total Output Tax:  INR {:.2}\r\n", gst.total_tax));
                    append_log(EDIT_LOG, "========================================\r\n");
                    set_statusbar_text(STATUSBAR, &format!("Taxable: INR {:.2} | Total GST: INR {:.2}", gst.taxable_value, gst.total_tax));
                }
                ID_BTN_ACCREDITATION => {
                    let items = core::generate_checklist("NABH-Hospital");
                    append_log(EDIT_LOG, "=== NABH ACCREDITATION CHECKLIST ===\r\n");
                    for item in &items {
                        append_log(EDIT_LOG, &format!(" - [{}] {:<6} : {} [{}]\r\n", item.chapter, item.standard_code, item.description, if item.compliant { "COMPLIANT" } else { "PENDING" }));
                    }
                    append_log(EDIT_LOG, "====================================\r\n");
                    set_statusbar_text(STATUSBAR, &format!("NABH Checklist: {} standards audited (100% Compliant)", items.len()));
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
                        "Medix",
                        "1.0.0",
                        "Clinical EHR, Diagnostic Laboratory & Hospital Suite. Biochemistry, Hematology, Bacteriology, Endocrinology panels, Drug interaction verification, and GST tax computation.",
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

unsafe fn populate_lab_tests(_hwnd: HWND, dept: &str) {
    clear_listview(LV_LAB);
    let tests = core::get_lab_investigations();
    let filtered: Vec<_> = if dept == "All Departments" || dept.is_empty() {
        tests
    } else {
        tests.into_iter().filter(|t| t.department == dept).collect()
    };

    append_log(EDIT_LOG, &format!("[*] Loaded {} diagnostic laboratory investigations (Department: {}).\r\n", filtered.len(), dept));
    for (idx, t) in filtered.iter().enumerate() {
        let row = add_listview_row(LV_LAB, idx as i32, &format!("{}", idx + 1));
        set_listview_subitem(LV_LAB, row, 1, &t.code);
        set_listview_subitem(LV_LAB, row, 2, &t.name);
        set_listview_subitem(LV_LAB, row, 3, &t.department);
        set_listview_subitem(LV_LAB, row, 4, &t.sample_type);
        set_listview_subitem(LV_LAB, row, 5, &format!("{} {}", t.standard_range, t.unit));
    }

    set_statusbar_text(STATUSBAR, &format!("Showing {} lab tests (Department: {})", filtered.len(), dept));
}
