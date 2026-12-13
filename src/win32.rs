#![allow(dead_code, non_snake_case, non_camel_case_types, clippy::all)]

use std::ffi::c_void;

pub type HWND = isize;
pub type HDC = isize;
pub type HBITMAP = isize;
pub type HGDIOBJ = isize;
pub type HBRUSH = isize;
pub type HPEN = isize;
pub type HFONT = isize;
pub type HICON = isize;
pub type HCURSOR = isize;
pub type HMENU = isize;
pub type HINSTANCE = isize;
pub type HGLOBAL = isize;
pub type HANDLE = isize;
pub type HKEY = isize;
pub type HRESULT = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type COLORREF = u32;

pub type GpGraphics = c_void;
pub type GpBitmap = c_void;
pub type GpPath = c_void;
pub type GpImage = c_void;
pub type GpPen = c_void;
pub type GpBrush = c_void;
pub type GpFontFamily = c_void;
pub type GpFont = c_void;
pub type GpStringFormat = c_void;
pub type GpAdjustableArrowCap = c_void;
pub type GpStatus = i32;

pub type WndProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

// Window messages
pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_NOTIFY: u32 = 0x004E;
pub const WM_HSCROLL: u32 = 0x0114;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_USER: u32 = 0x0400;
pub const WM_APP: u32 = 0x8000;

pub const WM_TRAYICON: u32 = WM_APP + 1;
pub const WM_APP_CAPTURE: u32 = WM_APP + 2;
pub const WM_APP_CLOSE_OVERLAY: u32 = WM_APP + 3;

// Window styles
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
pub const WS_BORDER: u32 = 0x0080_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_GROUP: u32 = 0x0002_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_EX_DLGMODALFRAME: u32 = 0x0000_0001;
pub const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;

pub const BS_PUSHBUTTON: u32 = 0x0000;
pub const BS_DEFPUSHBUTTON: u32 = 0x0001;
pub const BS_AUTOCHECKBOX: u32 = 0x0003;
pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BST_UNCHECKED: usize = 0;
pub const BST_CHECKED: usize = 1;

pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const CBS_HASSTRINGS: u32 = 0x0200;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_SETCURSEL: u32 = 0x014E;
pub const CBN_SELCHANGE: u32 = 1;

pub const ES_CENTER: u32 = 0x0001;
pub const ES_READONLY: u32 = 0x0800;
pub const ES_NUMBER: u32 = 0x2000;
pub const EN_CHANGE: u32 = 0x0300;
pub const SS_LEFT: u32 = 0x0000;
pub const SS_CENTER: u32 = 0x0001;

pub const COLOR_BTNFACE: i32 = 15;
pub const COLOR_WINDOW: i32 = 5;

pub const MB_OK: u32 = 0x0000_0000;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const MB_ICONWARNING: u32 = 0x0000_0030;

pub const CURSOR_SHOWING: u32 = 0x0000_0001;
pub const DI_NORMAL: u32 = 0x0003;

pub const ICC_BAR_CLASSES: u32 = 0x0000_0004;
pub const ICC_TAB_CLASSES: u32 = 0x0000_0008;

pub const TCM_FIRST: u32 = 0x1300;
pub const TCM_INSERTITEMW: u32 = TCM_FIRST + 62;
pub const TCM_GETCURSEL: u32 = TCM_FIRST + 11;
pub const TCM_SETCURSEL: u32 = TCM_FIRST + 12;
pub const TCIF_TEXT: u32 = 0x0001;
pub const TCN_SELCHANGE: i32 = -551;

pub const TBM_GETPOS: u32 = WM_USER;
pub const TBM_SETPOS: u32 = WM_USER + 5;
pub const TBM_SETRANGEMIN: u32 = WM_USER + 7;
pub const TBM_SETRANGEMAX: u32 = WM_USER + 8;
pub const TBM_SETTICFREQ: u32 = WM_USER + 20;
pub const TBS_AUTOTICKS: u32 = 0x0001;

pub const GWLP_WNDPROC: i32 = -4;
pub const MF_DEFAULT: u32 = 0x0000_1000;
pub const SW_SHOWNOACTIVATE: i32 = 4;

pub const ES_LEFT: u32 = 0x0000;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_WANTRETURN: u32 = 0x1000;

pub const CS_DBLCLKS: u32 = 0x0008;
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;

// ShowWindow / SetWindowPos
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const HWND_TOPMOST: HWND = -1;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const HWND_BOTTOM: HWND = 1;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;

// System metrics
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;

// GDI raster ops / DIB
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const CAPTUREBLT: u32 = 0x4000_0000;
pub const BI_RGB: u32 = 0;
pub const DIB_RGB_COLORS: u32 = 0;
pub const TRANSPARENT: i32 = 1;
pub const OPAQUE: i32 = 2;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const FW_NORMAL: i32 = 400;
pub const FW_BOLD: i32 = 700;

// Cursors
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_IBEAM: *const u16 = 32513 as *const u16;
pub const IDC_CROSS: *const u16 = 32515 as *const u16;
pub const IDC_SIZENWSE: *const u16 = 32642 as *const u16;
pub const IDC_SIZENESW: *const u16 = 32643 as *const u16;
pub const IDC_SIZEWE: *const u16 = 32644 as *const u16;
pub const IDC_SIZENS: *const u16 = 32645 as *const u16;
pub const IDC_SIZEALL: *const u16 = 32646 as *const u16;
pub const IDC_HAND: *const u16 = 32649 as *const u16;

// Virtual keys
pub const VK_RETURN: usize = 0x0D;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_SNAPSHOT: u32 = 0x2C;
pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_MENU: i32 = 0x12;
pub const VK_LWIN: i32 = 0x5B;
pub const VK_RWIN: i32 = 0x5C;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;
pub const VK_LCONTROL: u32 = 0xA2;
pub const VK_RCONTROL: u32 = 0xA3;
pub const VK_LMENU: u32 = 0xA4;
pub const VK_RMENU: u32 = 0xA5;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_C: usize = 0x43;
pub const VK_S: u32 = 0x53;
pub const VK_Z: usize = 0x5A;
pub const VK_F1: u32 = 0x70;
pub const VK_F2: u32 = 0x71;

// Hotkey modifiers
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

// Clipboard / Global memory
pub const CF_BITMAP: u32 = 2;
pub const CF_DIB: u32 = 8;
pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const GMEM_ZEROINIT: u32 = 0x0040;
pub const GHND: u32 = GMEM_MOVEABLE | GMEM_ZEROINIT;

// Shell tray icon
pub const NIM_ADD: u32 = 0x0000_0000;
pub const NIM_MODIFY: u32 = 0x0000_0001;
pub const NIM_DELETE: u32 = 0x0000_0002;
pub const NIF_MESSAGE: u32 = 0x0000_0001;
pub const NIF_ICON: u32 = 0x0000_0002;
pub const NIF_TIP: u32 = 0x0000_0004;
pub const NIF_INFO: u32 = 0x0000_0010;
pub const NIIF_INFO: u32 = 0x0000_0001;
pub const NIIF_WARNING: u32 = 0x0000_0002;
pub const NIIF_ERROR: u32 = 0x0000_0003;

// Menus
pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const MF_CHECKED: u32 = 0x0000_0008;
pub const MF_UNCHECKED: u32 = 0x0000_0000;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;
pub const TPM_RETURNCMD: u32 = 0x0100;

// Save dialog
pub const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
pub const OFN_HIDEREADONLY: u32 = 0x0000_0004;
pub const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
pub const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

// Registry
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const KEY_QUERY_VALUE: u32 = 0x0001;
pub const REG_SZ: u32 = 1;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

// DPI
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;

// GDI+ constants
pub const SmoothingModeAntiAlias: i32 = 4;
pub const SmoothingModeHighQuality: i32 = 2;
pub const TextRenderingHintClearTypeGridFit: i32 = 5;
pub const TextRenderingHintAntiAlias: i32 = 4;
pub const LineCapRound: i32 = 2;
pub const LineJoinRound: i32 = 2;
pub const PixelFormat32bppARGB: i32 = 0x0026_200A;
pub const PixelFormat32bppRGB: i32 = 0x0002_2009;
pub const UnitPixel: i32 = 2;
pub const FontStyleRegular: i32 = 0;
pub const FontStyleBold: i32 = 1;
pub const StringAlignmentNear: i32 = 0;
pub const StringAlignmentCenter: i32 = 1;

// GDI+ Image encoders
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const CLSID_PNG: GUID = GUID {
    data1: 0x557CF406,
    data2: 0x1A04,
    data3: 0x11D3,
    data4: [0x9A, 0x73, 0x00, 0x00, 0xF8, 0x1E, 0xF3, 0x2E],
};
pub const CLSID_JPEG: GUID = GUID {
    data1: 0x557CF401,
    data2: 0x1A04,
    data3: 0x11D3,
    data4: [0x9A, 0x73, 0x00, 0x00, 0xF8, 0x1E, 0xF3, 0x2E],
};
pub const CLSID_BMP: GUID = GUID {
    data1: 0x557CF400,
    data2: 0x1A04,
    data3: 0x11D3,
    data4: [0x9A, 0x73, 0x00, 0x00, 0xF8, 0x1E, 0xF3, 0x2E],
};
pub const ENCODER_QUALITY: GUID = GUID {
    data1: 0x1D5BE4B5,
    data2: 0xFA4A,
    data3: 0x452D,
    data4: [0x9C, 0xDD, 0x5D, 0xB3, 0x51, 0x05, 0xE7, 0xEB],
};

#[repr(C)]
pub struct EncoderParameter {
    pub Guid: GUID,
    pub NumberOfValues: u32,
    pub Type: u32,
    pub Value: *mut c_void,
}

#[repr(C)]
pub struct EncoderParameters {
    pub Count: u32,
    pub Parameter: [EncoderParameter; 1],
}

pub const EncoderParameterValueTypeLong: u32 = 4;

#[repr(C)]
pub struct CURSORINFO {
    pub cbSize: u32,
    pub flags: u32,
    pub hCursor: HCURSOR,
    pub ptScreenPos: POINT,
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[repr(C)]
pub struct TCITEMW {
    pub mask: u32,
    pub dwState: u32,
    pub dwStateMask: u32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
}

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: usize,
    pub code: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RECT {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    pub fn normalized(&self) -> Self {
        Self {
            left: self.left.min(self.right),
            top: self.top.min(self.bottom),
            right: self.left.max(self.right),
            bottom: self.top.max(self.bottom),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WndProc,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RGBQUAD {
    pub rgbBlue: u8,
    pub rgbGreen: u8,
    pub rgbRed: u8,
    pub rgbReserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: BOOL,
    pub xHotspot: u32,
    pub yHotspot: u32,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uTimeoutOrVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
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
    pub lCustData: LPARAM,
    pub lpfnHook: *const c_void,
    pub lpTemplateName: *const u16,
    pub pvReserved: *mut c_void,
    pub dwReserved: u32,
    pub FlagsEx: u32,
}

#[repr(C)]
pub struct GdiplusStartupInput {
    pub GdiplusVersion: u32,
    pub DebugEventCallback: *const c_void,
    pub SuppressBackgroundThread: BOOL,
    pub SuppressExternalCodecs: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SYSTEMTIME {
    pub wYear: u16,
    pub wMonth: u16,
    pub wDayOfWeek: u16,
    pub wDay: u16,
    pub wHour: u16,
    pub wMinute: u16,
    pub wSecond: u16,
    pub wMilliseconds: u16,
}

// IStream minimal vtable (for GDI+ save to memory)
#[repr(C)]
pub struct STATSTG {
    pub pwcsName: *mut u16,
    pub type_: u32,
    pub cbSize: u64,
    pub mtime: u64,
    pub ctime: u64,
    pub atime: u64,
    pub grfMode: u32,
    pub grfLocksSupported: u32,
    pub clsid: GUID,
    pub grfStateBits: u32,
    pub reserved: u32,
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDpiAwarenessContext(value: isize) -> BOOL;
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn SetWindowPos(
        hwnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> BOOL;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostMessageW(hwnd: HWND, msg: u32, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    pub fn BeginPaint(hwnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hwnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn InvalidateRect(hwnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn SetCapture(hwnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn RegisterHotKey(hwnd: HWND, id: i32, fsModifiers: u32, vk: u32) -> BOOL;
    pub fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: u32,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> i32;
    pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn GetWindowTextW(hwnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn SendMessageW(hwnd: HWND, msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(uFormat: u32, hMem: HGLOBAL) -> HGLOBAL;
    pub fn RegisterClipboardFormatW(lpszFormat: *const u16) -> u32;
    pub fn GetClipboardSequenceNumber() -> u32;
    pub fn GetOpenClipboardWindow() -> HWND;
    pub fn IsClipboardFormatAvailable(format: u32) -> BOOL;
    pub fn SetTimer(hwnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn GetCursorInfo(pci: *mut CURSORINFO) -> BOOL;
    pub fn GetIconInfo(hIcon: HICON, piconinfo: *mut ICONINFO) -> BOOL;
    pub fn DrawIconEx(
        hdc: HDC,
        xLeft: i32,
        yTop: i32,
        hIcon: HICON,
        cxWidth: i32,
        cyWidth: i32,
        istepIfAniCur: u32,
        hbrFlickerFreeDraw: HBRUSH,
        diFlags: u32,
    ) -> BOOL;
    pub fn EnableWindow(hwnd: HWND, bEnable: BOOL) -> BOOL;
    pub fn SetWindowTextW(hwnd: HWND, lpString: *const u16) -> BOOL;
    pub fn MessageBoxW(hwnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    pub fn GetSysColorBrush(nIndex: i32) -> HBRUSH;
    pub fn SetWindowLongPtrW(hwnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn CallWindowProcW(lpPrevWndFunc: isize, hwnd: HWND, msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn IsWindow(hwnd: HWND) -> BOOL;
    pub fn MapVirtualKeyW(uCode: u32, uMapType: u32) -> u32;
    pub fn AdjustWindowRectEx(lpRect: *mut RECT, dwStyle: u32, bMenu: BOOL, dwExStyle: u32) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn AdjustWindowRectExForDpi(
        lpRect: *mut RECT,
        dwStyle: u32,
        bMenu: BOOL,
        dwExStyle: u32,
        dpi: u32,
    ) -> BOOL;
    pub fn GetDpiForSystem() -> u32;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn TrackMouseEvent(lpEventTrack: *mut c_void) -> BOOL;
    pub fn GetKeyNameTextW(lParam: i32, lpString: *mut u16, cchSize: i32) -> i32;
    pub fn SetMenuDefaultItem(hMenu: HMENU, uItem: u32, fByPos: u32) -> BOOL;
    pub fn CheckMenuItem(hMenu: HMENU, uIDCheckItem: u32, uCheck: u32) -> u32;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: u32) -> isize;
    pub fn GetMonitorInfoW(hMonitor: isize, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn SetWindowsHookExW(
        idHook: i32,
        lpfn: unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT,
        hmod: HINSTANCE,
        dwThreadId: u32,
    ) -> isize;
    pub fn UnhookWindowsHookEx(hhk: isize) -> BOOL;
    pub fn CallNextHookEx(hhk: isize, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetAsyncKeyState(vKey: i32) -> i16;
}

pub const WH_KEYBOARD_LL: i32 = 13;

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vkCode: u32,
    pub scanCode: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

pub const MONITOR_DEFAULTTONEAREST: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(picce: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn BitBlt(
        hdc: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdcSrc: HDC,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: u32,
    ) -> HBITMAP;
    pub fn CreateBitmap(nWidth: i32, nHeight: i32, nPlanes: u32, nBitCount: u32, lpBits: *const c_void) -> HBITMAP;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: u32,
        bUnderline: u32,
        bStrikeOut: u32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: *const u16,
    ) -> HFONT;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: *mut u16, nSize: u32) -> u32;
    pub fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> HGLOBAL;
    pub fn GlobalLock(hMem: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(hMem: HGLOBAL) -> BOOL;
    pub fn GlobalFree(hMem: HGLOBAL) -> HGLOBAL;
    pub fn GlobalSize(hMem: HGLOBAL) -> usize;
    pub fn Sleep(dwMilliseconds: u32);
    pub fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

#[repr(C)]
pub struct CHOOSECOLORW {
    pub lStructSize: u32,
    pub hwndOwner: HWND,
    pub hInstance: HWND,
    pub rgbResult: COLORREF,
    pub lpCustColors: *mut COLORREF,
    pub Flags: u32,
    pub lCustData: LPARAM,
    pub lpfnHook: *const c_void,
    pub lpTemplateName: *const u16,
}

pub const CC_RGBINIT: u32 = 0x0000_0001;
pub const CC_FULLOPEN: u32 = 0x0000_0002;
pub const CC_ANYCOLOR: u32 = 0x0000_0100;

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
    pub fn ChooseColorW(lpcc: *mut CHOOSECOLORW) -> BOOL;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CreateStreamOnHGlobal(
        hGlobal: HGLOBAL,
        fDeleteOnRelease: BOOL,
        ppstm: *mut *mut c_void,
    ) -> HRESULT;
    pub fn GetHGlobalFromStream(pstm: *mut c_void, phglobal: *mut HGLOBAL) -> HRESULT;
    pub fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: u32) -> HRESULT;
    pub fn CoUninitialize();
    pub fn CoCreateInstance(
        rclsid: *const GUID,
        pUnkOuter: *mut c_void,
        dwClsContext: u32,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT;
}

pub const COINIT_APARTMENTTHREADED: u32 = 0x2;
pub const CLSCTX_INPROC_SERVER: u32 = 0x1;
pub const FOS_PICKFOLDERS: u32 = 0x0000_0020;
pub const FOS_FORCEFILESYSTEM: u32 = 0x0000_0040;
pub const SIGDN_FILESYSPATH: u32 = 0x8005_8000;

pub const CLSID_FILE_OPEN_DIALOG: GUID = GUID {
    data1: 0xDC1C_5A9C,
    data2: 0xE88A,
    data3: 0x4DDE,
    data4: [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7],
};

pub const IID_I_FILE_OPEN_DIALOG: GUID = GUID {
    data1: 0xD57C_7288,
    data2: 0xD4AD,
    data3: 0x4768,
    data4: [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60],
};

/// Opens the modern Windows File Explorer folder picker (`IFileOpenDialog` + `FOS_PICKFOLDERS`).
pub unsafe fn pick_folder_modern(owner: HWND, title: &str) -> Option<String> {
    let hr_init = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
    let need_uninit = hr_init >= 0;

    let mut dlg: *mut c_void = std::ptr::null_mut();
    let hr = CoCreateInstance(
        &CLSID_FILE_OPEN_DIALOG,
        std::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        &IID_I_FILE_OPEN_DIALOG,
        &mut dlg,
    );
    if hr < 0 || dlg.is_null() {
        if need_uninit {
            CoUninitialize();
        }
        return None;
    }

    let vtbl = *(dlg as *const *const *const c_void);
    let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
    let show: extern "system" fn(*mut c_void, HWND) -> HRESULT = std::mem::transmute(*vtbl.add(3));
    let set_options: extern "system" fn(*mut c_void, u32) -> HRESULT = std::mem::transmute(*vtbl.add(9));
    let get_options: extern "system" fn(*mut c_void, *mut u32) -> HRESULT = std::mem::transmute(*vtbl.add(10));
    let set_title: extern "system" fn(*mut c_void, *const u16) -> HRESULT = std::mem::transmute(*vtbl.add(17));
    let get_result: extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT = std::mem::transmute(*vtbl.add(20));

    let mut opts: u32 = 0;
    if get_options(dlg, &mut opts) >= 0 {
        let _ = set_options(dlg, opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
    }
    let wtitle = wide(title);
    let _ = set_title(dlg, wtitle.as_ptr());

    let mut result_path: Option<String> = None;
    if show(dlg, owner) >= 0 {
        let mut item: *mut c_void = std::ptr::null_mut();
        if get_result(dlg, &mut item) >= 0 && !item.is_null() {
            let item_vtbl = *(item as *const *const *const c_void);
            let item_release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*item_vtbl.add(2));
            let get_display_name: extern "system" fn(*mut c_void, u32, *mut *mut u16) -> HRESULT =
                std::mem::transmute(*item_vtbl.add(5));
            let mut ppsz: *mut u16 = std::ptr::null_mut();
            if get_display_name(item, SIGDN_FILESYSPATH, &mut ppsz) >= 0 && !ppsz.is_null() {
                let mut len = 0usize;
                while *ppsz.add(len) != 0 {
                    len += 1;
                }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(ppsz, len));
                CoTaskMemFree(ppsz as *mut c_void);
                if !s.is_empty() {
                    result_path = Some(s);
                }
            }
            item_release(item);
        }
    }

    release(dlg);
    if need_uninit {
        CoUninitialize();
    }
    result_path
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut HKEY) -> i32;
    pub fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: u32,
        lpClass: *const u16,
        dwOptions: u32,
        samDesired: u32,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut u32,
    ) -> i32;
    pub fn RegSetValueExW(hKey: HKEY, lpValueName: *const u16, Reserved: u32, dwType: u32, lpData: *const u8, cbData: u32) -> i32;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> i32;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    pub fn RegCloseKey(hKey: HKEY) -> i32;
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> GpStatus;
    pub fn GdiplusShutdown(token: usize);
    pub fn GdipCreateFromHDC(hdc: HDC, graphics: *mut *mut GpGraphics) -> GpStatus;
    pub fn GdipGetImageGraphicsContext(image: *mut GpImage, graphics: *mut *mut GpGraphics) -> GpStatus;
    pub fn GdipDeleteGraphics(graphics: *mut GpGraphics) -> GpStatus;
    pub fn GdipSetSmoothingMode(graphics: *mut GpGraphics, mode: i32) -> GpStatus;
    pub fn GdipSetTextRenderingHint(graphics: *mut GpGraphics, hint: i32) -> GpStatus;
    pub fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut GpBitmap,
    ) -> GpStatus;
    pub fn GdipDisposeImage(image: *mut GpImage) -> GpStatus;
    pub fn GdipSaveImageToFile(
        image: *mut GpImage,
        filename: *const u16,
        clsidEncoder: *const GUID,
        encoderParams: *const c_void,
    ) -> GpStatus;
    pub fn GdipSaveImageToStream(
        image: *mut GpImage,
        stream: *mut c_void,
        clsidEncoder: *const GUID,
        encoderParams: *const c_void,
    ) -> GpStatus;
    pub fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut GpPen) -> GpStatus;
    pub fn GdipDeletePen(pen: *mut GpPen) -> GpStatus;
    pub fn GdipSetPenStartCap(pen: *mut GpPen, startCap: i32) -> GpStatus;
    pub fn GdipSetPenEndCap(pen: *mut GpPen, endCap: i32) -> GpStatus;
    pub fn GdipSetPenLineJoin(pen: *mut GpPen, lineJoin: i32) -> GpStatus;
    pub fn GdipCreateAdjustableArrowCap(
        height: f32,
        width: f32,
        isFilled: BOOL,
        cap: *mut *mut GpAdjustableArrowCap,
    ) -> GpStatus;
    pub fn GdipSetPenCustomEndCap(pen: *mut GpPen, customCap: *mut GpAdjustableArrowCap) -> GpStatus;
    pub fn GdipDeleteCustomLineCap(customCap: *mut GpAdjustableArrowCap) -> GpStatus;
    pub fn GdipCreateSolidFill(color: u32, brush: *mut *mut GpBrush) -> GpStatus;
    pub fn GdipDeleteBrush(brush: *mut GpBrush) -> GpStatus;
    pub fn GdipDrawLine(graphics: *mut GpGraphics, pen: *mut GpPen, x1: f32, y1: f32, x2: f32, y2: f32) -> GpStatus;
    pub fn GdipDrawLines(graphics: *mut GpGraphics, pen: *mut GpPen, points: *const PointF, count: i32) -> GpStatus;
    pub fn GdipDrawRectangle(graphics: *mut GpGraphics, pen: *mut GpPen, x: f32, y: f32, w: f32, h: f32) -> GpStatus;
    pub fn GdipFillRectangle(graphics: *mut GpGraphics, brush: *mut GpBrush, x: f32, y: f32, w: f32, h: f32) -> GpStatus;
    pub fn GdipDrawEllipse(graphics: *mut GpGraphics, pen: *mut GpPen, x: f32, y: f32, w: f32, h: f32) -> GpStatus;
    pub fn GdipFillEllipse(graphics: *mut GpGraphics, brush: *mut GpBrush, x: f32, y: f32, w: f32, h: f32) -> GpStatus;
    pub fn GdipCreateFontFamilyFromName(name: *const u16, collection: *const c_void, fontFamily: *mut *mut GpFontFamily) -> GpStatus;
    pub fn GdipDeleteFontFamily(fontFamily: *mut GpFontFamily) -> GpStatus;
    pub fn GdipCreateFont(fontFamily: *const GpFontFamily, emSize: f32, style: i32, unit: i32, font: *mut *mut GpFont) -> GpStatus;
    pub fn GdipDeleteFont(font: *mut GpFont) -> GpStatus;
    pub fn GdipCreateStringFormat(formatAttributes: i32, language: u16, format: *mut *mut GpStringFormat) -> GpStatus;
    pub fn GdipDeleteStringFormat(format: *mut GpStringFormat) -> GpStatus;
    pub fn GdipSetStringFormatAlign(format: *mut GpStringFormat, align: i32) -> GpStatus;
    pub fn GdipSetStringFormatLineAlign(format: *mut GpStringFormat, align: i32) -> GpStatus;
    pub fn GdipDrawString(
        graphics: *mut GpGraphics,
        string: *const u16,
        length: i32,
        font: *const GpFont,
        layoutRect: *const RectF,
        stringFormat: *const GpStringFormat,
        brush: *const GpBrush,
    ) -> GpStatus;
    pub fn GdipCreatePath(brushMode: i32, path: *mut *mut GpPath) -> GpStatus;
    pub fn GdipDeletePath(path: *mut GpPath) -> GpStatus;
    pub fn GdipAddPathArc(path: *mut GpPath, x: f32, y: f32, w: f32, h: f32, startAngle: f32, sweepAngle: f32) -> GpStatus;
    pub fn GdipClosePathFigure(path: *mut GpPath) -> GpStatus;
    pub fn GdipFillPath(graphics: *mut GpGraphics, brush: *mut GpBrush, path: *mut GpPath) -> GpStatus;
    pub fn GdipDrawPath(graphics: *mut GpGraphics, pen: *mut GpPen, path: *mut GpPath) -> GpStatus;
    pub fn GdipScaleWorldTransform(graphics: *mut GpGraphics, sx: f32, sy: f32, order: i32) -> GpStatus;
    pub fn GdipSetPenDashStyle(pen: *mut GpPen, dashStyle: i32) -> GpStatus;
    pub fn GdipSetPenDashOffset(pen: *mut GpPen, offset: f32) -> GpStatus;
    pub fn GdipSetClipRectI(graphics: *mut GpGraphics, x: i32, y: i32, w: i32, h: i32, combineMode: i32) -> GpStatus;
    pub fn GdipResetClip(graphics: *mut GpGraphics) -> GpStatus;
}

#[link(name = "winmm")]
extern "system" {
    pub fn timeBeginPeriod(uPeriod: u32) -> u32;
    pub fn timeEndPeriod(uPeriod: u32) -> u32;
}

#[repr(C)]
pub struct BROWSEINFOW {
    pub hwndOwner: HWND,
    pub pidlRoot: *const c_void,
    pub pszDisplayName: *mut u16,
    pub lpszTitle: *const u16,
    pub ulFlags: u32,
    pub lpfn: *const c_void,
    pub lParam: LPARAM,
    pub iImage: i32,
}

pub const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
pub const BIF_NEWDIALOGSTYLE: u32 = 0x0040;

#[link(name = "shell32")]
extern "system" {
    pub fn SHBrowseForFolderW(lpbi: *mut BROWSEINFOW) -> *mut c_void;
    pub fn SHGetPathFromIDListW(pidl: *const c_void, pszPath: *mut u16) -> BOOL;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoTaskMemFree(pv: *mut c_void);
}

pub const DASH_STYLE_DASH: i32 = 1;
pub const MATRIX_ORDER_PREPEND: i32 = 0;
pub const COMBINE_MODE_REPLACE: i32 = 0;

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(
        hwnd: HWND,
        dwAttribute: u32,
        pvAttribute: *const c_void,
        cbAttribute: u32,
    ) -> HRESULT;
}

pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn copy_wide_into(dst: &mut [u16], s: &str) {
    let mut i = 0;
    for u in s.encode_utf16() {
        if i + 1 >= dst.len() {
            break;
        }
        dst[i] = u;
        i += 1;
    }
    if i < dst.len() {
        dst[i] = 0;
    }
}

pub fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

pub fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// Release a COM interface pointer via IUnknown::Release (vtable slot 2).
pub unsafe fn com_release(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let vtable = *(ptr as *const *const *const c_void);
    let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtable.add(2));
    release(ptr);
}

pub fn timestamp_string() -> String {
    unsafe {
        let mut st = SYSTEMTIME {
            wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0,
            wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0,
        };
        GetLocalTime(&mut st);
        format!(
            "{:04}{:02}{:02}_{:02}{:02}{:02}",
            st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
        )
    }
}
