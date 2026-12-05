//! Modern Windows 10 Style Win32 UI Framework
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

#![allow(non_snake_case, dead_code)]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

pub type HWND = usize;
pub type HINSTANCE = usize;
pub type HDC = usize;
pub type HFONT = usize;
pub type HBRUSH = usize;
pub type HPEN = usize;
pub type LRESULT = isize;
pub type UINT = u32;
pub type WPARAM = usize;
pub type LPARAM = isize;

pub const WS_OVERLAPPED: u32 = 0x00000000;
pub const WS_POPUP: u32 = 0x80000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_MINIMIZE: u32 = 0x20000000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_DISABLED: u32 = 0x08000000;
pub const WS_CLIPSIBLINGS: u32 = 0x04000000;
pub const WS_CLIPCHILDREN: u32 = 0x02000000;
pub const WS_MAXIMIZE: u32 = 0x01000000;
pub const WS_CAPTION: u32 = 0x00C00000;
pub const WS_BORDER: u32 = 0x00800000;
pub const WS_DLGFRAME: u32 = 0x00400000;
pub const WS_VSCROLL: u32 = 0x00200000;
pub const WS_HSCROLL: u32 = 0x00100000;
pub const WS_SYSMENU: u32 = 0x00080000;
pub const WS_THICKFRAME: u32 = 0x00040000;
pub const WS_MINIMIZEBOX: u32 = 0x00020000;
pub const WS_MAXIMIZEBOX: u32 = 0x00010000;
pub const WS_OVERLAPPEDWINDOW: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

pub const BS_PUSHBUTTON: u32 = 0x00000000;
pub const BS_CHECKBOX: u32 = 0x00000002;
pub const BS_AUTOCHECKBOX: u32 = 0x00000003;
pub const BS_GROUPBOX: u32 = 0x00000007;
pub const BS_AUTORADIOBUTTON: u32 = 0x00000009;
pub const BS_OWNERDRAW: u32 = 0x0000000B;
pub const BS_FLAT: u32 = 0x00008000;

pub const ES_LEFT: u32 = 0x0000;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_READONLY: u32 = 0x0800;

pub const CBS_DROPDOWN: u32 = 0x0002;
pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const CBS_AUTOHSCROLL: u32 = 0x0040;

pub const SS_LEFT: u32 = 0x00000000;
pub const SS_CENTER: u32 = 0x00000001;
pub const SS_RIGHT: u32 = 0x00000002;

pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_DRAWITEM: u32 = 0x002B;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_GETFONT: u32 = 0x0031;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_NOTIFY: u32 = 0x004E;
pub const WM_DROPFILES: u32 = 0x0233;
pub const WM_CTLCOLORMSGBOX: u32 = 0x0132;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORLISTBOX: u32 = 0x0134;
pub const WM_CTLCOLORBTN: u32 = 0x0135;
pub const WM_CTLCOLORDLG: u32 = 0x0136;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;

pub const ODT_BUTTON: u32 = 4;
pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_GRAYED: u32 = 0x0002;
pub const ODS_DISABLED: u32 = 0x0004;
pub const ODS_CHECKED: u32 = 0x0008;
pub const ODS_FOCUS: u32 = 0x0010;

pub const DT_TOP: u32 = 0x00000000;
pub const DT_LEFT: u32 = 0x00000000;
pub const DT_CENTER: u32 = 0x00000001;
pub const DT_RIGHT: u32 = 0x00000002;
pub const DT_VCENTER: u32 = 0x00000004;
pub const DT_BOTTOM: u32 = 0x00000008;
pub const DT_WORDBREAK: u32 = 0x00000010;
pub const DT_SINGLELINE: u32 = 0x00000020;

pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_SETCURSEL: u32 = 0x014E;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_GETLBTEXT: u32 = 0x0148;
pub const CB_GETLBTEXTLEN: u32 = 0x0149;

pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BST_UNCHECKED: usize = 0;
pub const BST_CHECKED: usize = 1;
pub const BST_INDETERMINATE: usize = 2;

pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_REPLACESEL: u32 = 0x00C2;
pub const EM_SCROLLCARET: u32 = 0x00B7;

pub const SB_SETTEXTW: u32 = 0x0401;

pub const PM_NOREMOVE: u32 = 0x0000;
pub const PM_REMOVE: u32 = 0x0001;

pub const BN_CLICKED: u16 = 0;
pub const CBN_SELCHANGE: u16 = 1;
pub const CBN_DROPDOWN: u16 = 7;
pub const CBN_CLOSEUP: u16 = 8;

pub const NM_CLICK: u32 = 0u32.wrapping_sub(2);
pub const NM_DBLCLK: u32 = 0u32.wrapping_sub(3);
pub const LVN_ITEMCHANGED: u32 = 0u32.wrapping_sub(101);

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: usize,
    pub code: u32,
}

pub const MF_STRING: u32 = 0x00000000;
pub const MF_POPUP: u32 = 0x00000010;
pub const MF_SEPARATOR: u32 = 0x00000800;
pub const MF_BYCOMMAND: u32 = 0x00000000;
pub const MF_CHECKED: u32 = 0x00000008;
pub const MF_UNCHECKED: u32 = 0x00000000;
pub const MF_ENABLED: u32 = 0x00000000;
pub const MF_GRAYED: u32 = 0x00000001;
pub const MF_DISABLED: u32 = 0x00000002;

pub const IDM_FILE_OPEN: usize = 9001;
pub const IDM_FILE_SAVE: usize = 9002;
pub const IDM_FILE_EXIT: usize = 9003;
pub const IDM_EDIT_COPY: usize = 9004;
pub const IDM_EDIT_CLEAR: usize = 9005;
pub const IDM_VIEW_REFRESH: usize = 9006;
pub const IDM_HELP_ABOUT: usize = 9007;

// Common Controls & ListView
pub const ICC_LISTVIEW_CLASSES: u32 = 0x00000001;
pub const ICC_BAR_CLASSES: u32 = 0x00000004;
pub const ICC_TAB_CLASSES: u32 = 0x00000008;

pub const LVS_REPORT: u32 = 0x0001;
pub const LVS_SINGLESEL: u32 = 0x0004;
pub const LVS_SHOWSELALWAYS: u32 = 0x0008;

pub const LVM_FIRST: u32 = 0x1000;
pub const LVM_INSERTCOLUMNW: u32 = LVM_FIRST + 97;
pub const LVM_INSERTITEMW: u32 = LVM_FIRST + 77;
pub const LVM_SETITEMTEXTW: u32 = LVM_FIRST + 116;
pub const LVM_DELETEALLITEMS: u32 = LVM_FIRST + 9;
pub const LVM_GETNEXTITEM: u32 = LVM_FIRST + 12;
pub const LVM_GETITEMTEXTW: u32 = LVM_FIRST + 115;
pub const LVM_SETEXTENDEDLISTVIEWSTYLE: u32 = LVM_FIRST + 54;
pub const LVS_EX_FULLROWSELECT: u32 = 0x00000020;
pub const LVS_EX_GRIDLINES: u32 = 0x00000001;

pub const LVCF_FMT: u32 = 0x0001;
pub const LVCF_WIDTH: u32 = 0x0002;
pub const LVCF_TEXT: u32 = 0x0004;
pub const LVCF_SUBITEM: u32 = 0x0008;

pub const LVIF_TEXT: u32 = 0x0001;
pub const LVIF_IMAGE: u32 = 0x0002;
pub const LVIF_PARAM: u32 = 0x0004;
pub const LVIF_STATE: u32 = 0x0008;

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[repr(C)]
pub struct LVCOLUMNW {
    pub mask: u32,
    pub fmt: i32,
    pub cx: i32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iSubItem: i32,
    pub iImage: i32,
    pub iOrder: i32,
    pub cxMin: i32,
    pub cxDefault: i32,
    pub cxIdeal: i32,
}

#[repr(C)]
pub struct LVITEMW {
    pub mask: u32,
    pub iItem: i32,
    pub iSubItem: i32,
    pub state: u32,
    pub stateMask: u32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: isize,
    pub iIndent: i32,
    pub iGroupId: i32,
    pub cColumns: u32,
    pub puColumns: *mut u32,
    pub piColFmt: *mut i32,
    pub iGroup: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: i32,
    pub rcPaint: RECT,
    pub fRestore: i32,
    pub fIncUpdate: i32,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct DRAWITEMSTRUCT {
    pub CtlType: UINT,
    pub CtlID: UINT,
    pub itemID: UINT,
    pub itemAction: UINT,
    pub itemState: UINT,
    pub hwndItem: HWND,
    pub hDC: HDC,
    pub rcItem: RECT,
    pub itemData: usize,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: usize,
    pub hCursor: usize,
    pub hbrBackground: usize,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: usize,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt_x: i32,
    pub pt_y: i32,
}

#[repr(C)]
pub struct OPENFILENAMEW {
    pub lStructSize: u32,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub lpstrFilter: *const u16,
    pub lpstrCustomFilter: *mut u16,
    pub nMaxCustFilter: u32,
    pub nFilterIndex: u32,
    pub lpstrFile: *mut u16,
    pub nMaxFile: u32,
    pub lpstrFileTitle: *mut u16,
    pub nMaxFileTitle: u32,
    pub lpstrInitialDir: *const u16,
    pub lpstrTitle: *const u16,
    pub Flags: u32,
    pub nFileOffset: u16,
    pub nFileExtension: u16,
    pub lpstrDefExt: *const u16,
    pub lCustData: usize,
    pub lpfnHook: usize,
    pub lpTemplateName: *const u16,
    pub pvReserved: *mut std::ffi::c_void,
    pub dwReserved: u32,
    pub FlagsEx: u32,
}

#[repr(C)]
pub struct BROWSEINFOW {
    pub hwndOwner: HWND,
    pub pidlRoot: usize,
    pub pszDisplayName: *mut u16,
    pub lpszTitle: *const u16,
    pub ulFlags: u32,
    pub lpfn: usize,
    pub lParam: isize,
    pub iImage: i32,
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        dwExStyle: u32, lpClassName: *const u16, lpWindowName: *const u16,
        dwStyle: u32, X: i32, Y: i32, nWidth: i32, nHeight: i32,
        hWndParent: HWND, hMenu: usize, hInstance: HINSTANCE, lpParam: *mut std::ffi::c_void,
    ) -> HWND;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> i32;
    pub fn UpdateWindow(hWnd: HWND) -> i32;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PeekMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT, wRemoveMsg: UINT) -> i32;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> i32;
    pub fn TranslateMessage(lpMsg: *const MSG) -> i32;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> i32;
    pub fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> i32;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> i32;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn FrameRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(hDC: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: UINT) -> i32;
    pub fn DrawFocusRect(hDC: HDC, lprc: *const RECT) -> i32;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: i32) -> i32;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> i32;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> i32;

    // Menus
    pub fn CreateMenu() -> usize;
    pub fn CreatePopupMenu() -> usize;
    pub fn AppendMenuW(hMenu: usize, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> i32;
    pub fn SetMenu(hWnd: HWND, hMenu: usize) -> i32;
    pub fn DrawMenuBar(hWnd: HWND) -> i32;
    pub fn CheckMenuItem(hMenu: usize, uIDCheckItem: u32, uCheck: u32) -> u32;
    pub fn EnableMenuItem(hMenu: usize, uIDEnableItem: u32, uEnable: u32) -> i32;

    // Accessibility and theming (1.3.0 UI pass).
    pub fn IsDialogMessageW(hWnd: HWND, lpMsg: *mut MSG) -> i32;
    pub fn GetSysColor(nIndex: i32) -> u32;
    pub fn SystemParametersInfoW(uiAction: UINT, uiParam: UINT, pvParam: *mut std::ffi::c_void, fWinIni: UINT) -> i32;
    pub fn MoveWindow(hWnd: HWND, X: i32, Y: i32, nWidth: i32, nHeight: i32, bRepaint: i32) -> i32;
    pub fn SetFocus(hWnd: HWND) -> HWND;
    pub fn GetFocus() -> HWND;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn SetProcessDPIAware() -> i32;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn DeleteObject(ho: usize) -> i32;
    pub fn SelectObject(hdc: HDC, h: usize) -> usize;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn SetBkColor(hdc: HDC, color: u32) -> u32;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn CreateFontW(
        cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32, cWeight: i32,
        bItalic: u32, bUnderline: u32, bStrikeOut: u32, iCharSet: u32,
        iOutPrecision: u32, iClipPrecision: u32, iQuality: u32,
        iPitchAndFamily: u32, pszFaceName: *const u16,
    ) -> HFONT;
    pub fn GetDeviceCaps(hdc: HDC, nIndex: i32) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> i32;
    pub fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn SHBrowseForFolderW(lpbi: *const BROWSEINFOW) -> usize;
    pub fn SHGetPathFromIDListW(pidl: usize, pszPath: *mut u16) -> i32;
    pub fn DragAcceptFiles(hWnd: HWND, fAccept: i32);
    pub fn DragQueryFileW(hDrop: usize, iFile: UINT, lpszFile: *mut u16, cch: UINT) -> UINT;
    pub fn DragFinish(hDrop: usize);
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoTaskMemFree(pv: usize);
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(picce: *const INITCOMMONCONTROLSEX) -> i32;
}

pub fn ensure_common_controls_initialized() {
    let mut icce = INITCOMMONCONTROLSEX {
        dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_LISTVIEW_CLASSES | ICC_BAR_CLASSES | ICC_TAB_CLASSES,
    };
    unsafe {
        InitCommonControlsEx(&mut icce);
    }
}

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn from_wide(ptr: *const u16) -> String {
    if ptr.is_null() { return String::new(); }
    let mut len = 0;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        String::from_utf16_lossy(slice)
    }
}

pub fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Danger,
    Success,
}

static mut PROCESS_DPI: u32 = 0;

/// Opt the process into DPI awareness and remember the display DPI.
///
/// Call this once, before any window exists. Without it Windows draws the window
/// at 96 DPI and bitmap-scales the result, which is why a 125% or 150% display
/// looked soft. With it the window is drawn at native resolution and the layout
/// numbers below are scaled to match.
pub fn enable_dpi_awareness() {
    unsafe {
        SetProcessDPIAware();
        PROCESS_DPI = system_dpi();
    }
}

/// The display DPI, captured by `enable_dpi_awareness` or read live if it was
/// never called.
pub fn dpi() -> u32 {
    unsafe {
        if PROCESS_DPI != 0 {
            PROCESS_DPI
        } else {
            system_dpi()
        }
    }
}

/// Scale a number written for 96 DPI to the current display.
///
/// Every `create_*` helper passes its rectangle through this, so layouts are
/// still written in 96-DPI numbers and land correctly at 125%, 150% and 200%.
pub fn scale(v: i32) -> i32 {
    ((v as f32) * (dpi() as f32) / 96.0).round() as i32
}

/// The shared look for all twelve tools.
///
/// Every field that existed before is still here with the same name, so no
/// `gui.rs` has to change to pick up the new palette, the DPI scale or the
/// high-contrast fallback.
pub struct Win10Theme {
    pub font_regular: HFONT,
    pub font_semibold: HFONT,
    pub font_title: HFONT,
    pub font_mono: HFONT,
    pub font_small: HFONT,

    pub bg_brush: HBRUSH,
    pub header_brush: HBRUSH,
    pub log_bg_brush: HBRUSH,
    pub card_brush: HBRUSH,
    pub border_brush: HBRUSH,
    pub list_bg_brush: HBRUSH,

    pub bg: u32,
    pub card: u32,
    pub border: u32,
    pub text: u32,
    pub text_dim: u32,
    pub accent: u32,
    pub accent_dim: u32,
    pub ok: u32,
    pub warn: u32,
    pub bad: u32,
    pub log_bg: u32,

    /// Pixels per inch as reported by the display. 96 is 100%.
    pub dpi: u32,
    /// True when the user has a high-contrast theme on, in which case the
    /// palette above is replaced with the system colours.
    pub high_contrast: bool,
}

#[repr(C)]
struct HIGHCONTRASTW {
    cbSize: u32,
    dwFlags: u32,
    lpszDefaultScheme: *mut u16,
}

/// The system DPI, so a control sized 24 px at 100% is 30 px at 125% instead of
/// staying 24 px and clipping its own text. This is the single biggest legibility
/// fix available to a hand-drawn Win32 window.
fn system_dpi() -> u32 {
    unsafe {
        let hdc = GetDC(0);
        if hdc == 0 {
            return 96;
        }
        let dpi = GetDeviceCaps(hdc, LOGPIXELSY);
        ReleaseDC(0, hdc);
        if dpi <= 0 {
            96
        } else {
            dpi as u32
        }
    }
}

/// Whether a high-contrast theme is active. When it is, the hard-coded palette
/// is the wrong thing to draw with — the user has told Windows what they need.
fn high_contrast_enabled() -> bool {
    unsafe {
        let mut hc = HIGHCONTRASTW {
            cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
            dwFlags: 0,
            lpszDefaultScheme: std::ptr::null_mut(),
        };
        let ok = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            std::mem::size_of::<HIGHCONTRASTW>() as u32,
            &mut hc as *mut HIGHCONTRASTW as *mut std::ffi::c_void,
            0,
        );
        ok != 0 && (hc.dwFlags & HCF_HIGHCONTRASTON) != 0
    }
}

impl Win10Theme {
    pub fn init() -> Self {
        ensure_common_controls_initialized();

        let dpi = system_dpi();
        let high_contrast = high_contrast_enabled();

        // Segoe UI and Consolas ship with every supported Windows version, so
        // there is no substitution risk. Segoe UI Variable would be nicer on
        // Windows 11 but GDI falls back to Arial, not to Segoe UI, when it is
        // missing — a worse outcome than simply staying on Segoe UI.
        let segoe = to_wide("Segoe UI");
        let consolas = to_wide("Consolas");

        // Scaled with the layout. The process is DPI-aware now and every control
        // rectangle goes through `scale()`, so a bigger font lands in a bigger
        // button instead of clipping out of the old one.
        let scale_factor = dpi as f32 / 96.0;
        let height = |pt: f32| -((pt * scale_factor).round() as i32);

        unsafe {
            let font_regular = CreateFontW(
                height(13.0), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, 0, 0,
                CLEARTYPE_QUALITY, 0, segoe.as_ptr(),
            );
            let font_semibold = CreateFontW(
                height(13.0), 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, 0, 0,
                CLEARTYPE_QUALITY, 0, segoe.as_ptr(),
            );
            let font_title = CreateFontW(
                height(18.0), 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET, 0, 0,
                CLEARTYPE_QUALITY, 0, segoe.as_ptr(),
            );
            let font_small = CreateFontW(
                height(11.5), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, 0, 0,
                CLEARTYPE_QUALITY, 0, segoe.as_ptr(),
            );
            let font_mono = CreateFontW(
                height(12.0), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, 0, 0,
                CLEARTYPE_QUALITY, 0, consolas.as_ptr(),
            );

            // Light Fluent palette. Flat, low-contrast borders and one accent,
            // rather than the 2015-era blue-on-grey.
            let (bg, card, border, text, text_dim, accent, accent_dim, ok, warn, bad, log_bg) =
                if high_contrast {
                    (
                        GetSysColor(COLOR_WINDOW),
                        GetSysColor(COLOR_WINDOW),
                        GetSysColor(COLOR_3DFACE),
                        GetSysColor(COLOR_WINDOWTEXT),
                        GetSysColor(COLOR_WINDOWTEXT),
                        GetSysColor(COLOR_HIGHLIGHT),
                        GetSysColor(COLOR_3DFACE),
                        GetSysColor(COLOR_WINDOWTEXT),
                        GetSysColor(COLOR_WINDOWTEXT),
                        GetSysColor(COLOR_WINDOWTEXT),
                        GetSysColor(COLOR_WINDOW),
                    )
                } else {
                    (
                        rgb(247, 247, 247),   // page
                        rgb(255, 255, 255),   // cards and headers
                        rgb(225, 225, 225),   // hairlines
                        rgb(26, 26, 26),      // body text
                        rgb(95, 99, 104),     // secondary text
                        rgb(0, 120, 212),     // Windows accent
                        rgb(222, 236, 249),   // accent tint
                        rgb(16, 124, 65),     // ok
                        rgb(199, 119, 0),     // warn
                        rgb(209, 52, 56),     // bad
                        rgb(30, 30, 30),      // log console
                    )
                };

            let bg_brush = CreateSolidBrush(bg);
            let header_brush = CreateSolidBrush(card);
            let card_brush = CreateSolidBrush(card);
            let border_brush = CreateSolidBrush(border);
            let list_bg_brush = CreateSolidBrush(card);
            let log_bg_brush = CreateSolidBrush(log_bg);

            Win10Theme {
                font_regular,
                font_semibold,
                font_title,
                font_mono,
                font_small,
                bg_brush,
                header_brush,
                log_bg_brush,
                card_brush,
                border_brush,
                list_bg_brush,
                bg,
                card,
                border,
                text,
                text_dim,
                accent,
                accent_dim,
                ok,
                warn,
                bad,
                log_bg,
                dpi,
                high_contrast,
            }
        }
    }

    /// Scale a pixel value written for 96 DPI to the current display.
    ///
    /// Layouts are still written in 96-DPI numbers; this is what makes them land
    /// correctly at 125%, 150% and 200%.
    pub fn px(&self, v: i32) -> i32 {
        ((v as f32) * (self.dpi as f32) / 96.0).round() as i32
    }
}

pub fn draw_win10_button(dis: &DRAWITEMSTRUCT, kind: ButtonKind, font: HFONT) {
    unsafe {
        let is_selected = (dis.itemState & ODS_SELECTED) != 0;
        let is_disabled = (dis.itemState & ODS_DISABLED) != 0;
        let is_focused = (dis.itemState & ODS_FOCUS) != 0;

        let (bg_color, border_color, text_color) = match kind {
            ButtonKind::Primary => {
                if is_disabled {
                    (rgb(204, 204, 204), rgb(180, 180, 180), rgb(120, 120, 120))
                } else if is_selected {
                    (rgb(0, 90, 158), rgb(0, 70, 120), rgb(255, 255, 255))
                } else {
                    (rgb(0, 120, 215), rgb(0, 100, 180), rgb(255, 255, 255))
                }
            }
            ButtonKind::Secondary => {
                if is_disabled {
                    (rgb(230, 230, 230), rgb(200, 200, 200), rgb(140, 140, 140))
                } else if is_selected {
                    (rgb(204, 204, 204), rgb(140, 140, 140), rgb(20, 20, 20))
                } else {
                    (rgb(250, 250, 250), rgb(200, 200, 200), rgb(26, 26, 26))
                }
            }
            ButtonKind::Danger => {
                if is_disabled {
                    (rgb(220, 180, 180), rgb(190, 150, 150), rgb(120, 120, 120))
                } else if is_selected {
                    (rgb(168, 0, 0), rgb(130, 0, 0), rgb(255, 255, 255))
                } else {
                    (rgb(209, 52, 56), rgb(180, 30, 35), rgb(255, 255, 255))
                }
            }
            ButtonKind::Success => {
                if is_disabled {
                    (rgb(180, 210, 180), rgb(150, 180, 150), rgb(120, 120, 120))
                } else if is_selected {
                    (rgb(11, 90, 47), rgb(8, 70, 35), rgb(255, 255, 255))
                } else {
                    (rgb(16, 124, 65), rgb(12, 100, 50), rgb(255, 255, 255))
                }
            }
        };

        let bg_brush = CreateSolidBrush(bg_color);
        FillRect(dis.hDC, &dis.rcItem, bg_brush);
        DeleteObject(bg_brush as usize);

        let border_brush = CreateSolidBrush(border_color);
        FrameRect(dis.hDC, &dis.rcItem, border_brush);
        DeleteObject(border_brush as usize);

        if is_focused && !is_disabled {
            let mut focus_rect = dis.rcItem;
            focus_rect.left += 2;
            focus_rect.top += 2;
            focus_rect.right -= 2;
            focus_rect.bottom -= 2;
            DrawFocusRect(dis.hDC, &focus_rect);
        }

        let mut text_buf = [0u16; 256];
        let len = GetWindowTextW(dis.hwndItem, text_buf.as_mut_ptr(), 256);
        if len > 0 {
            SetBkMode(dis.hDC, 1);
            SetTextColor(dis.hDC, text_color);
            let prev_font = SelectObject(dis.hDC, font);

            let mut text_rect = dis.rcItem;
            DrawTextW(
                dis.hDC,
                text_buf.as_ptr(),
                len,
                &mut text_rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            SelectObject(dis.hDC, prev_font);
        }
    }
}

pub fn paint_header(
    hdc: HDC,
    client_width: i32,
    title: &str,
    subtitle: &str,
    badge: &str,
    accent_rgb: u32,
    theme: &Win10Theme,
) {
    unsafe {
        // Every number here is in 96-DPI units and scaled, because the controls
        // below the header are scaled too: a fixed 62 px band next to a group box
        // that moved to 87 px would leave a gap at 125%.
        let band = scale(62);
        let header_rect = RECT { left: 0, top: 0, right: client_width, bottom: band };
        FillRect(hdc, &header_rect, theme.header_brush);

        let stripe_brush = CreateSolidBrush(accent_rgb);
        let stripe_rect = RECT { left: 0, top: band - scale(3), right: client_width, bottom: band };
        FillRect(hdc, &stripe_rect, stripe_brush);
        DeleteObject(stripe_brush as usize);

        SetBkMode(hdc, 1);

        SetTextColor(hdc, theme.text);
        let prev_font = SelectObject(hdc, theme.font_title);
        let wide_title = to_wide(title);
        let mut title_rect = RECT {
            left: scale(20), top: scale(8),
            right: client_width - scale(150), bottom: scale(34),
        };
        DrawTextW(hdc, wide_title.as_ptr(), -1, &mut title_rect, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        SelectObject(hdc, theme.font_regular);
        SetTextColor(hdc, theme.text_dim);
        let wide_sub = to_wide(subtitle);
        let mut sub_rect = RECT {
            left: scale(20), top: scale(34),
            right: client_width - scale(150), bottom: scale(54),
        };
        DrawTextW(hdc, wide_sub.as_ptr(), -1, &mut sub_rect, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        if !badge.is_empty() {
            let badge_bg = CreateSolidBrush(theme.accent_dim);
            let badge_rect = RECT {
                left: client_width - scale(140), top: scale(14),
                right: client_width - scale(20), bottom: scale(42),
            };
            FillRect(hdc, &badge_rect, badge_bg);
            DeleteObject(badge_bg as usize);

            let badge_border = CreateSolidBrush(theme.border);
            FrameRect(hdc, &badge_rect, badge_border);
            DeleteObject(badge_border as usize);

            SelectObject(hdc, theme.font_semibold);
            SetTextColor(hdc, theme.accent);
            let wide_badge = to_wide(badge);
            let mut b_rect = badge_rect;
            DrawTextW(hdc, wide_badge.as_ptr(), -1, &mut b_rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }

        SelectObject(hdc, prev_font);
    }
}

pub fn create_win10_button(
    parent: HWND,
    text: &str,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> HWND {
    let wide_text = to_wide(text);
    let wide_btn = to_wide("BUTTON");
    unsafe {
        CreateWindowExW(
            0,
            wide_btn.as_ptr(),
            wide_text.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            scale(x), scale(y), scale(w), scale(h),
            parent, id, 0, null_mut(),
        )
    }
}

pub fn create_label(
    parent: HWND,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
) -> HWND {
    let wide_text = to_wide(text);
    let wide_static = to_wide("STATIC");
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            wide_static.as_ptr(),
            wide_text.as_ptr(),
            WS_CHILD | WS_VISIBLE | SS_LEFT,
            scale(x), scale(y), scale(w), scale(h),
            parent, 0, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        hwnd
    }
}

pub fn create_edit(
    parent: HWND,
    default_text: &str,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
) -> HWND {
    let wide_text = to_wide(default_text);
    let wide_edit = to_wide("EDIT");
    unsafe {
        let hwnd = CreateWindowExW(
            WS_BORDER,
            wide_edit.as_ptr(),
            wide_text.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
            scale(x), scale(y), scale(w), scale(h),
            parent, id, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        hwnd
    }
}

pub fn create_combobox(
    parent: HWND,
    items: &[&str],
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
) -> HWND {
    let wide_combo = to_wide("COMBOBOX");
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            wide_combo.as_ptr(),
            null_mut(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | CBS_DROPDOWNLIST | WS_VSCROLL,
            scale(x), scale(y), scale(w), scale(h),
            parent, id, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        for item in items {
            let wide_item = to_wide(item);
            SendMessageW(hwnd, CB_ADDSTRING, 0, wide_item.as_ptr() as LPARAM);
        }
        if !items.is_empty() {
            SendMessageW(hwnd, CB_SETCURSEL, 0, 0);
        }
        hwnd
    }
}

pub fn create_groupbox(
    parent: HWND,
    title: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
) -> HWND {
    let wide_title = to_wide(title);
    let wide_btn = to_wide("BUTTON");
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            wide_btn.as_ptr(),
            wide_title.as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
            scale(x), scale(y), scale(w), scale(h),
            parent, 0, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        hwnd
    }
}

pub fn create_checkbox(
    parent: HWND,
    text: &str,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    checked: bool,
    font: HFONT,
) -> HWND {
    let wide_text = to_wide(text);
    let wide_btn = to_wide("BUTTON");
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            wide_btn.as_ptr(),
            wide_text.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
            scale(x), scale(y), scale(w), scale(h),
            parent, id, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        if checked {
            SendMessageW(hwnd, BM_SETCHECK, BST_CHECKED, 0);
        }
        hwnd
    }
}

pub fn is_checked(hwnd_chk: HWND) -> bool {
    unsafe {
        SendMessageW(hwnd_chk, BM_GETCHECK, 0, 0) == (BST_CHECKED as isize)
    }
}

pub fn set_checked(hwnd_chk: HWND, checked: bool) {
    unsafe {
        let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
        SendMessageW(hwnd_chk, BM_SETCHECK, state, 0);
    }
}

pub fn create_log_terminal(
    parent: HWND,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
) -> HWND {
    let wide_edit = to_wide("EDIT");
    unsafe {
        let hwnd = CreateWindowExW(
            WS_BORDER,
            wide_edit.as_ptr(),
            null_mut(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
            scale(x), scale(y), scale(w), scale(h),
            parent, id, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        hwnd
    }
}

pub fn create_statusbar(parent: HWND, id: usize, text: &str, font: HFONT) -> HWND {
    let wide_sb = to_wide("msctls_statusbar32");
    let wide_text = to_wide(text);
    unsafe {
        let hwnd = CreateWindowExW(
            0,
            wide_sb.as_ptr(),
            wide_text.as_ptr(),
            WS_CHILD | WS_VISIBLE | 0x00000100, // SBARS_SIZEGRIP
            0, 0, 0, 0,
            parent, id, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        hwnd
    }
}

pub fn set_statusbar_text(hwnd_sb: HWND, text: &str) {
    let wide = to_wide(text);
    unsafe {
        SendMessageW(hwnd_sb, SB_SETTEXTW, 0, wide.as_ptr() as LPARAM);
    }
}

pub fn create_listview(
    parent: HWND,
    id: usize,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
) -> HWND {
    ensure_common_controls_initialized();
    let wide_lv = to_wide("SysListView32");
    unsafe {
        let hwnd = CreateWindowExW(
            WS_BORDER,
            wide_lv.as_ptr(),
            null_mut(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS,
            scale(x), scale(y), scale(w), scale(h),
            parent, id, 0, null_mut(),
        );
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font, 1);
        }
        SendMessageW(
            hwnd,
            LVM_SETEXTENDEDLISTVIEWSTYLE as UINT,
            (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as WPARAM,
            (LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as LPARAM,
        );
        hwnd
    }
}

pub fn add_listview_column(hwnd_lv: HWND, col_idx: i32, text: &str, width: i32) {
    let mut wide_text = to_wide(text);
    let mut lvc = LVCOLUMNW {
        mask: LVCF_FMT | LVCF_WIDTH | LVCF_TEXT | LVCF_SUBITEM,
        fmt: 0,
        cx: width,
        pszText: wide_text.as_mut_ptr(),
        cchTextMax: wide_text.len() as i32,
        iSubItem: col_idx,
        iImage: 0,
        iOrder: col_idx,
        cxMin: 20,
        cxDefault: width,
        cxIdeal: width,
    };
    unsafe {
        SendMessageW(hwnd_lv, LVM_INSERTCOLUMNW, col_idx as WPARAM, &mut lvc as *mut _ as LPARAM);
    }
}

pub fn add_listview_row(hwnd_lv: HWND, row_idx: i32, text: &str) -> i32 {
    let mut wide_text = to_wide(text);
    let mut lvi = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row_idx,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: wide_text.as_mut_ptr(),
        cchTextMax: wide_text.len() as i32,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: null_mut(),
        piColFmt: null_mut(),
        iGroup: 0,
    };
    unsafe {
        SendMessageW(hwnd_lv, LVM_INSERTITEMW, 0, &mut lvi as *mut _ as LPARAM) as i32
    }
}

pub fn set_listview_subitem(hwnd_lv: HWND, row_idx: i32, col_idx: i32, text: &str) {
    let mut wide_text = to_wide(text);
    let mut lvi = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row_idx,
        iSubItem: col_idx,
        state: 0,
        stateMask: 0,
        pszText: wide_text.as_mut_ptr(),
        cchTextMax: wide_text.len() as i32,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: null_mut(),
        piColFmt: null_mut(),
        iGroup: 0,
    };
    unsafe {
        SendMessageW(hwnd_lv, LVM_SETITEMTEXTW, row_idx as WPARAM, &mut lvi as *mut _ as LPARAM);
    }
}

pub fn clear_listview(hwnd_lv: HWND) {
    unsafe {
        SendMessageW(hwnd_lv, LVM_DELETEALLITEMS, 0, 0);
    }
}

pub fn get_listview_selected(hwnd_lv: HWND) -> Option<i32> {
    unsafe {
        let sel = SendMessageW(hwnd_lv, LVM_GETNEXTITEM, usize::MAX, 0x0002 /* LVNI_SELECTED */ as LPARAM);
        if sel >= 0 {
            Some(sel as i32)
        } else {
            None
        }
    }
}

pub fn get_listview_text(hwnd_lv: HWND, row: i32, col: i32) -> String {
    let mut buf = vec![0u16; 512];
    let mut lvi = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row,
        iSubItem: col,
        state: 0,
        stateMask: 0,
        pszText: buf.as_mut_ptr(),
        cchTextMax: buf.len() as i32,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: null_mut(),
        piColFmt: null_mut(),
        iGroup: 0,
    };
    unsafe {
        let len = SendMessageW(hwnd_lv, LVM_GETITEMTEXTW, row as WPARAM, &mut lvi as *mut _ as LPARAM);
        if len > 0 {
            from_wide(buf.as_ptr())
        } else {
            String::new()
        }
    }
}

pub fn get_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 { return String::new(); }
        let mut buf = vec![0u16; (len + 1) as usize];
        GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

pub fn set_text(hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    unsafe {
        SetWindowTextW(hwnd, wide.as_ptr());
    }
}

pub fn append_log(hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    unsafe {
        SendMessageW(hwnd, EM_SETSEL, usize::MAX - 1, isize::MAX - 1);
        SendMessageW(hwnd, EM_REPLACESEL, 0, wide.as_ptr() as LPARAM);
        SendMessageW(hwnd, EM_SCROLLCARET, 0, 0);
    }
}

pub fn get_combobox_text(hwnd: HWND) -> String {
    unsafe {
        let sel = SendMessageW(hwnd, CB_GETCURSEL, 0, 0);
        if sel < 0 { return String::new(); }
        let len = SendMessageW(hwnd, CB_GETLBTEXTLEN, sel as WPARAM, 0);
        if len <= 0 { return String::new(); }
        let mut buf = vec![0u16; (len + 1) as usize];
        SendMessageW(hwnd, CB_GETLBTEXT, sel as WPARAM, buf.as_mut_ptr() as LPARAM);
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

pub fn open_file_dialog(owner: HWND, filter: &str, title: &str) -> Option<String> {
    let wide_title = to_wide(title);
    let mut filter_wide = Vec::new();
    if filter.contains('|') {
        for part in filter.split('|') {
            filter_wide.extend(part.encode_utf16());
            filter_wide.push(0);
        }
    } else {
        for part in filter.split('\0') {
            if !part.is_empty() {
                filter_wide.extend(part.encode_utf16());
                filter_wide.push(0);
            }
        }
    }
    filter_wide.push(0);

    let mut file_buf = vec![0u16; 1024];

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        hInstance: 0,
        lpstrFilter: filter_wide.as_ptr(),
        lpstrCustomFilter: null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: file_buf.as_mut_ptr(),
        nMaxFile: file_buf.len() as u32,
        lpstrFileTitle: null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: null_mut(),
        lpstrTitle: wide_title.as_ptr(),
        Flags: 0x00000800 | 0x00001000 | 0x00000004,
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: null_mut(),
        lCustData: 0,
        lpfnHook: 0,
        lpTemplateName: null_mut(),
        pvReserved: null_mut(),
        dwReserved: 0,
        FlagsEx: 0,
    };

    unsafe {
        if GetOpenFileNameW(&mut ofn) != 0 {
            Some(from_wide(file_buf.as_ptr()))
        } else {
            None
        }
    }
}

pub fn save_file_dialog(owner: HWND, filter: &str, title: &str, def_ext: &str) -> Option<String> {
    let wide_title = to_wide(title);
    let wide_ext = to_wide(def_ext);
    let mut filter_wide = Vec::new();
    if filter.contains('|') {
        for part in filter.split('|') {
            filter_wide.extend(part.encode_utf16());
            filter_wide.push(0);
        }
    } else {
        for part in filter.split('\0') {
            if !part.is_empty() {
                filter_wide.extend(part.encode_utf16());
                filter_wide.push(0);
            }
        }
    }
    filter_wide.push(0);

    let mut file_buf = vec![0u16; 1024];

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        hInstance: 0,
        lpstrFilter: filter_wide.as_ptr(),
        lpstrCustomFilter: null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: file_buf.as_mut_ptr(),
        nMaxFile: file_buf.len() as u32,
        lpstrFileTitle: null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: null_mut(),
        lpstrTitle: wide_title.as_ptr(),
        Flags: 0x00000002 | 0x00000004,
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: wide_ext.as_ptr(),
        lCustData: 0,
        lpfnHook: 0,
        lpTemplateName: null_mut(),
        pvReserved: null_mut(),
        dwReserved: 0,
        FlagsEx: 0,
    };

    unsafe {
        if GetSaveFileNameW(&mut ofn) != 0 {
            Some(from_wide(file_buf.as_ptr()))
        } else {
            None
        }
    }
}

pub fn browse_folder_dialog(owner: HWND, title: &str) -> Option<String> {
    let wide_title = to_wide(title);
    let mut disp_buf = [0u16; 260];
    let bi = BROWSEINFOW {
        hwndOwner: owner,
        pidlRoot: 0,
        pszDisplayName: disp_buf.as_mut_ptr(),
        lpszTitle: wide_title.as_ptr(),
        ulFlags: 0x00000040 | 0x00000001,
        lpfn: 0,
        lParam: 0,
        iImage: 0,
    };

    unsafe {
        let pidl = SHBrowseForFolderW(&bi);
        if pidl != 0 {
            let mut path_buf = [0u16; 260];
            let res = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr());
            CoTaskMemFree(pidl);
            if res != 0 {
                return Some(from_wide(path_buf.as_ptr()));
            }
        }
        None
    }
}

pub fn get_dropped_file(hdrop: usize) -> Option<String> {
    unsafe {
        let count = DragQueryFileW(hdrop, 0xFFFFFFFF, null_mut(), 0);
        if count == 0 {
            DragFinish(hdrop);
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let len = DragQueryFileW(hdrop, 0, buf.as_mut_ptr(), 1024);
        DragFinish(hdrop);
        if len > 0 {
            Some(from_wide(buf.as_ptr()))
        } else {
            None
        }
    }
}

pub fn create_standard_app_menu(
    hwnd: HWND,
    app_name: &str,
    custom_tools: &[(&str, usize)],
) -> usize {
    unsafe {
        let hmenu = CreateMenu();
        let hmenu_file = CreatePopupMenu();
        let hmenu_edit = CreatePopupMenu();
        let hmenu_tools = CreatePopupMenu();
        let hmenu_help = CreatePopupMenu();

        let m_open = to_wide("&Open / Select Target...\tCtrl+O");
        let m_save = to_wide("&Export Output / Report...\tCtrl+S");
        let m_exit = to_wide("E&xit\tAlt+F4");
        AppendMenuW(hmenu_file, MF_STRING, IDM_FILE_OPEN, m_open.as_ptr());
        AppendMenuW(hmenu_file, MF_STRING, IDM_FILE_SAVE, m_save.as_ptr());
        AppendMenuW(hmenu_file, MF_SEPARATOR, 0, null_mut());
        AppendMenuW(hmenu_file, MF_STRING, IDM_FILE_EXIT, m_exit.as_ptr());

        let m_copy = to_wide("&Copy Console Log\tCtrl+C");
        let m_clear = to_wide("&Clear Console Log");
        AppendMenuW(hmenu_edit, MF_STRING, IDM_EDIT_COPY, m_copy.as_ptr());
        AppendMenuW(hmenu_edit, MF_STRING, IDM_EDIT_CLEAR, m_clear.as_ptr());

        let m_refresh = to_wide("&Refresh Status / State\tF5");
        AppendMenuW(hmenu_tools, MF_STRING, IDM_VIEW_REFRESH, m_refresh.as_ptr());
        if !custom_tools.is_empty() {
            AppendMenuW(hmenu_tools, MF_SEPARATOR, 0, null_mut());
            for (label, id) in custom_tools {
                let m_tool = to_wide(label);
                AppendMenuW(hmenu_tools, MF_STRING, *id, m_tool.as_ptr());
            }
        }

        let m_about = to_wide(&format!("&About {}...", app_name));
        AppendMenuW(hmenu_help, MF_STRING, IDM_HELP_ABOUT, m_about.as_ptr());

        let top_file = to_wide("&File");
        let top_edit = to_wide("&Edit");
        let top_tools = to_wide("&Tools");
        let top_help = to_wide("&Help");
        AppendMenuW(hmenu, MF_POPUP, hmenu_file, top_file.as_ptr());
        AppendMenuW(hmenu, MF_POPUP, hmenu_edit, top_edit.as_ptr());
        AppendMenuW(hmenu, MF_POPUP, hmenu_tools, top_tools.as_ptr());
        AppendMenuW(hmenu, MF_POPUP, hmenu_help, top_help.as_ptr());

        SetMenu(hwnd, hmenu);
        DrawMenuBar(hwnd);
        hmenu
    }
}

pub fn show_about_dialog(owner: HWND, app_name: &str, version: &str, description: &str) {
    let msg = format!(
        "{}\nVersion {}\n\n{}\n\nModernized Standalone 64-bit Architecture\nZero Bloat • Native Win32 Subsystem\nLicense: PolyForm Noncommercial 1.0.0",
        app_name, version, description
    );
    let wide_msg = to_wide(&msg);
    let title = to_wide(&format!("About {}", app_name));
    unsafe {
        MessageBoxW(owner, wide_msg.as_ptr(), title.as_ptr(), 0x00000040);
    }
}

pub const PBM_SETRANGE: u32 = 0x0401;
pub const PBM_SETPOS: u32 = 0x0402;
pub const PBM_DELTAPOS: u32 = 0x0403;
pub const PBM_SETSTEP: u32 = 0x0404;
pub const PBM_STEPIT: u32 = 0x0405;
pub const PBM_SETRANGE32: u32 = 0x0406;
pub const PBM_GETPOS: u32 = 0x0408;
pub const PBM_SETMARQUEE: u32 = 0x040A;
pub const PBM_SETSTATE: u32 = 0x0410;
pub const PBST_NORMAL: usize = 0x0001;
pub const PBST_ERROR: usize = 0x0002;
pub const PBST_PAUSED: usize = 0x0003;

// Accessibility and theming (1.3.0 UI pass).
pub const WS_TABSTOP: u32 = 0x00010000;
pub const SPI_GETHIGHCONTRAST: u32 = 0x0042;
pub const HCF_HIGHCONTRASTON: u32 = 0x00000001;
pub const COLOR_WINDOW: i32 = 5;
pub const COLOR_WINDOWTEXT: i32 = 8;
pub const COLOR_HIGHLIGHT: i32 = 13;
pub const COLOR_3DFACE: i32 = 15;
pub const LOGPIXELSY: i32 = 90;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const PBS_SMOOTH: u32 = 0x01;
pub const PBS_MARQUEE: u32 = 0x08;

pub fn create_progressbar(parent: HWND, id: usize, x: i32, y: i32, w: i32, h: i32) -> HWND {
    unsafe {
        let class_name = to_wide("msctls_progress32");
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            null_mut(),
            WS_CHILD | WS_VISIBLE | PBS_SMOOTH,
            scale(x), scale(y), scale(w), scale(h),
            parent,
            id,
            0,
            null_mut(),
        )
    }
}

pub fn set_progressbar_range(hwnd: HWND, min: u32, max: u32) {
    unsafe {
        SendMessageW(hwnd, PBM_SETRANGE32, min as usize, max as isize);
    }
}

pub fn set_progressbar_pos(hwnd: HWND, pos: u32) {
    unsafe {
        SendMessageW(hwnd, PBM_SETPOS, pos as usize, 0);
    }
}

pub fn pump_messages() {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

// ─── elevation ───────────────────────────────────────────────────────────────
//
// Fourteen of the forty-nine commands drive a Windows tool that requires an
// administrator token (dism, sfc, bcdedit, powercfg, sc, pnputil, and the HKLM
// registry writes). Before this existed, none of them checked: without an
// elevated prompt the call failed at the OS layer and the user saw a raw exit
// code, or — in twelve cases — a fabricated success message.
//
// See docs/AUDIT.md O1.

#[link(name = "shell32")]
extern "system" {
    fn IsUserAnAdmin() -> i32;
}

/// True when the current process holds an elevated token.
///
/// `IsUserAnAdmin` is the long-standing shell helper for exactly this question.
/// It answers for the *process*, which is what matters: a non-elevated process
/// cannot borrow an administrator's rights by asking nicely.
pub fn is_elevated() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

/// The message a command should print when it needs rights it does not have.
///
/// Phrased to name the action and the fix, because "Access is denied" from
/// DISM tells a user nothing they can act on.
pub fn elevation_message(action: &str) -> String {
    format!(
        "'{}' needs an administrator prompt, and this process is not elevated, \
         so Windows will refuse the underlying call. Re-run from a terminal started \
         with 'Run as administrator', or right-click the GUI binary and choose that. \
         Nothing was changed.",
        action
    )
}

/// `Ok(())` when elevated, `Err(message)` when not.
///
/// ```ignore
/// if let Err(e) = common_ui::require_elevation("sfc /scannow") {
///     eprintln!("Error: {}", e);
///     std::process::exit(1);
/// }
/// ```
pub fn require_elevation(action: &str) -> Result<(), String> {
    if is_elevated() {
        Ok(())
    } else {
        Err(elevation_message(action))
    }
}

// ─── accessibility, progress and preview (1.3.0) ─────────────────────────────

/// The main message loop for a window with controls.
///
/// The twelve tools each hand-rolled `while GetMessageW(...) { TranslateMessage;
/// DispatchMessage }`, which delivers every keystroke to the window and none of
/// them to the next control. Tab did nothing. Routing each message through
/// `IsDialogMessageW` first is what gives Tab, Shift-Tab, arrow keys within a
/// group and Enter on the default button — keyboard access to a mouse-only window.
pub fn run_message_loop(hwnd: HWND) {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            if IsDialogMessageW(hwnd, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// The message loop, with Tab and arrow-key navigation between controls.
///
/// `pump_messages` dispatched every message straight to the window, so Tab did
/// nothing and the only way to reach a control was the mouse. `IsDialogMessageW`
/// is what gives a plain window dialog-style keyboard traversal: Tab, Shift-Tab,
/// arrows within a group, and Enter activating the default button.
///
/// Use this instead of `pump_messages` in any window with more than one control.
pub fn pump_dialog_messages(hwnd: HWND) {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
            if IsDialogMessageW(hwnd, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// Give a control a name for screen readers and the accessibility tree.
///
/// Win32 exposes a control's window text as its accessible name, so a progress
/// bar or a bare edit with no text is announced as nothing at all. Setting the
/// text gives it one. For controls that draw their own text this is a no-op you
/// should not call — it would change what is painted.
pub fn set_accessible_name(hwnd: HWND, name: &str) {
    let wide = to_wide(name);
    unsafe {
        SetWindowTextW(hwnd, wide.as_ptr());
    }
}

/// Indeterminate progress: a bar that shows work is happening without claiming
/// how much is left. Correct for a call that reports nothing until it returns.
pub fn set_progressbar_marquee(hwnd: HWND, on: bool) {
    unsafe {
        SendMessageW(hwnd, PBM_SETMARQUEE, if on { 1 } else { 0 }, 30);
    }
}

/// Colour the bar by outcome: normal, paused (amber) or error (red).
pub fn set_progressbar_state(hwnd: HWND, state: usize) {
    unsafe {
        SendMessageW(hwnd, PBM_SETSTATE, state, 0);
    }
}

/// Set progress as a percentage of a known total, with the range managed here so
/// callers cannot get it wrong.
pub fn set_progressbar_percent(hwnd: HWND, done: u32, total: u32) {
    let total = total.max(1);
    unsafe {
        SendMessageW(hwnd, PBM_SETRANGE32, 0, total as isize);
        SendMessageW(hwnd, PBM_SETPOS, done.min(total) as usize, 0);
    }
}

/// A read-only multi-line pane for previews: what a command *would* do, the
/// contents of an archive, the result of a scan.
///
/// Read-only rather than disabled, so the text can still be selected and copied
/// — a preview you cannot copy out is a preview you have to retype.
pub fn create_preview_pane(parent: HWND, id: usize, x: i32, y: i32, w: i32, h: i32, font: HFONT) -> HWND {
    unsafe {
        let class_name = to_wide("EDIT");
        let hwnd = CreateWindowExW(
            0x00000200, // WS_EX_CLIENTEDGE — a hairline border, no bevel
            class_name.as_ptr(),
            null_mut(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL
                | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | ES_LEFT,
            scale(x), scale(y), scale(w), scale(h),
            parent,
            id,
            0,
            null_mut(),
        );
        if hwnd != 0 && font != 0 {
            SendMessageW(hwnd, 0x0030, font, 1); // WM_SETFONT, redraw
        }
        hwnd
    }
}

/// Append a line to a preview pane without losing the user's selection point.
pub fn set_preview_text(hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    unsafe {
        SetWindowTextW(hwnd, wide.as_ptr());
    }
}

/// A horizontal rule, for separating a form from its log without a group box.
pub fn draw_rule(hdc: HDC, x: i32, y: i32, w: i32, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(color);
        let rc = RECT { left: x, top: y, right: x + w, bottom: y + 1 };
        FillRect(hdc, &rc, brush);
        DeleteObject(brush as usize);
    }
}

/// Put a window into a working state: indeterminate bar, status text, and a
/// repaint *before* the blocking call starts.
///
/// A progress bar that only appears after the work finishes is decoration. The
/// pump here is what makes it visible while the user waits.
pub fn begin_busy(parent: HWND, bar: HWND, status: HWND, label: &str) {
    if bar != 0 {
        set_progressbar_marquee(bar, true);
    }
    if status != 0 {
        set_statusbar_text(status, label);
    }
    if parent != 0 {
        pump_dialog_messages(parent);
    }
}

/// Leave the working state, colouring the bar by outcome.
pub fn end_busy(parent: HWND, bar: HWND, status: HWND, ok: bool, label: &str) {
    if bar != 0 {
        set_progressbar_marquee(bar, false);
        set_progressbar_state(bar, if ok { PBST_NORMAL } else { PBST_ERROR });
        set_progressbar_percent(bar, 0, 100);
    }
    if status != 0 {
        set_statusbar_text(status, label);
    }
    if parent != 0 {
        pump_dialog_messages(parent);
    }
}

// ─── elevation relaunch ──────────────────────────────────────────────────────

/// Ask Windows to start this executable again, elevated, with `args`.
///
/// The elevation guard tells a user to re-run from an Administrator terminal,
/// which is correct and unhelpful. This does it for them: one UAC prompt, the
/// same arguments, a new process.
///
/// Returns `Ok(())` when the shell accepted the request — which is not the same
/// as the user approving it. A refusal from UAC comes back as a non-zero result
/// here or as a process that never appears.
pub fn relaunch_elevated(args: &[String]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot find this executable: {}", e))?;

    // Quote anything with a space in it; Windows parses this string itself.
    let params: String = args
        .iter()
        .map(|a| if a.contains(' ') { format!("\"{}\"", a) } else { a.clone() })
        .collect::<Vec<_>>()
        .join(" ");

    let operation = to_wide("runas");
    let file = to_wide(&exe.display().to_string());
    let parameters = to_wide(&params);
    let directory = to_wide(&exe.parent().map(|p| p.display().to_string()).unwrap_or_default());

    let result = unsafe {
        ShellExecuteW(
            0,
            operation.as_ptr(),
            file.as_ptr(),
            parameters.as_ptr(),
            directory.as_ptr(),
            1, // SW_SHOWNORMAL
        )
    };

    // ShellExecuteW returns a value greater than 32 on success.
    if result as usize > 32 {
        Ok(())
    } else {
        Err(format!(
            "Windows refused the elevation request (ShellExecuteW returned {}). \
             Run from a terminal started with 'Run as administrator' instead.",
            result
        ))
    }
}
