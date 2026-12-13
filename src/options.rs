use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr;

use crate::config::{default_save_dir, format_hotkey, next_screenshot_name, Config, SaveFormat};
use crate::win32::*;

const OPTIONS_CLASS: &str = "Cishoot.Options";
const TIMER_ANIM: usize = 2;

const CLIENT_W: i32 = 680;
const CLIENT_H: i32 = 500;

// PowerToys Settings Light Theme (Windows 11 Fluent / Mica)
const COL_BG: u32 = 0xFF_F3F3F3; // Mica light gray
const COL_CARD: u32 = 0xFF_FFFFFF; // Elevated white card
const COL_CARD_BORDER: u32 = 0xFF_E5E5E5; // Crisp 1px border
const COL_DIVIDER: u32 = 0xFF_EFEFEF;
const COL_CONTROL: u32 = 0xFF_F9F9F9; // Subtle inset well
const COL_CONTROL_HOVER: u32 = 0xFF_EAEAEA; // Hover tint
const COL_NAV_ACTIVE: u32 = 0xFF_E9E9E9; // Active sidebar item
const COL_TEXT: u32 = 0xFF_1A1A1A; // Primary ink
const COL_TEXT_MUTED: u32 = 0xFF_5C5C5C; // Secondary ink
const COL_TEXT_DIM: u32 = 0xFF_8A8A8A;
const COL_PRIMARY: u32 = 0xFF_0067C0; // Windows 11 / PowerToys Accent Blue
const COL_PRIMARY_HOVER: u32 = 0xFF_005FB8;
const COL_ACCENT: u32 = 0xFF_0067C0;
const COL_SUCCESS_BG: u32 = 0xFF_DFF6DD;
const COL_SUCCESS_TEXT: u32 = 0xFF_0F7B0F;
const COL_TOGGLE_OFF: u32 = 0xFF_8A8A8A;
const COL_KNOB: u32 = 0xFF_FFFFFF;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HitId {
    ToggleNotify,
    ToggleKeepSel,
    ToggleCursor,
    ToggleAutostart,
    ToggleHotkey,
    HotkeyBox,
    BrowseDir,
    ResetDir,
    FmtPng,
    FmtJpg,
    FmtBmp,
    BtnCancel,
    BtnSave,
}

#[derive(Clone, Copy)]
struct RectFBox {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl RectFBox {
    const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

// Logical layout grid (680x500 PowerToys 2-pane: 180px sidebar + 500px content)
const CARD_X: f32 = 204.0;
const CARD_W: f32 = 452.0;

const GENERAL_Y: f32 = 74.0;
const ROW_H: f32 = 34.0;
const GENERAL_H: f32 = ROW_H * 4.0;
const TOGGLE_X: f32 = 600.0;
const TOGGLE_W: f32 = 38.0;
const TOGGLE_H: f32 = 20.0;

const HOTKEY_Y: f32 = 232.0;
const HOTKEY_H: f32 = 54.0;
const HK_BOX: RectFBox = RectFBox::new(460.0, 242.0, 178.0, 34.0);

const SAVEDIR_Y: f32 = 308.0;
const SAVEDIR_H: f32 = 76.0;
const PATH_BOX: RectFBox = RectFBox::new(220.0, 318.0, 260.0, 30.0);
const BTN_RESET_DIR: RectFBox = RectFBox::new(488.0, 318.0, 60.0, 30.0);
const BTN_BROWSE: RectFBox = RectFBox::new(556.0, 318.0, 84.0, 30.0);

const FORMAT_Y: f32 = 404.0;
const FORMAT_H: f32 = 42.0;
const FMT_PNG_BOX: RectFBox = RectFBox::new(462.0, 411.0, 56.0, 28.0);
const FMT_JPG_BOX: RectFBox = RectFBox::new(522.0, 411.0, 56.0, 28.0);
const FMT_BMP_BOX: RectFBox = RectFBox::new(582.0, 411.0, 56.0, 28.0);

const BTN_CANCEL: RectFBox = RectFBox::new(466.0, 458.0, 90.0, 30.0);
const BTN_SAVE: RectFBox = RectFBox::new(566.0, 458.0, 90.0, 30.0);

struct OptionsState {
    hwnd: HWND,
    bb_dc: HDC,
    bb_bmp: HBITMAP,
    bb_old: HGDIOBJ,
    w: i32,
    h: i32,
    scale: f32,

    cfg: Config,
    autostart: bool,

    // Smooth toggle slide positions (0.0 = off, 1.0 = on)
    toggle_anim: [f32; 5],
    animating: bool,

    hover: Option<HitId>,
    recording_hotkey: bool,

    on_apply: fn(Config, bool),
    on_close: fn(),
}

thread_local! {
    static OPT_STATE: RefCell<Option<OptionsState>> = const { RefCell::new(None) };
    static OPT_HWND: RefCell<HWND> = const { RefCell::new(0) };
}

fn toggle_targets(st: &OptionsState) -> [f32; 5] {
    [
        if st.cfg.show_notifications { 1.0 } else { 0.0 },
        if st.cfg.keep_selection { 1.0 } else { 0.0 },
        if st.cfg.capture_cursor { 1.0 } else { 0.0 },
        if st.autostart { 1.0 } else { 0.0 },
        if st.cfg.hotkey_enabled { 1.0 } else { 0.0 },
    ]
}

fn row_toggle_rect(row: usize) -> RectFBox {
    let cy = GENERAL_Y + (row as f32) * ROW_H + ROW_H * 0.5;
    RectFBox::new(TOGGLE_X, cy - TOGGLE_H * 0.5, TOGGLE_W, TOGGLE_H)
}

fn row_hit_rect(row: usize) -> RectFBox {
    let ry = GENERAL_Y + (row as f32) * ROW_H + 3.0;
    RectFBox::new(CARD_X + 6.0, ry, CARD_W - 12.0, ROW_H - 6.0)
}

fn hotkey_toggle_rect() -> RectFBox {
    RectFBox::new(CARD_X + 16.0, HOTKEY_Y + (HOTKEY_H - TOGGLE_H) * 0.5, TOGGLE_W, TOGGLE_H)
}

fn hotkey_toggle_hit() -> RectFBox {
    RectFBox::new(CARD_X + 6.0, HOTKEY_Y + 6.0, 240.0, HOTKEY_H - 12.0)
}

fn hit_test(st: &OptionsState, px: f32, py: f32) -> Option<HitId> {
    if BTN_SAVE.contains(px, py) {
        return Some(HitId::BtnSave);
    }
    if BTN_CANCEL.contains(px, py) {
        return Some(HitId::BtnCancel);
    }
    if BTN_BROWSE.contains(px, py) {
        return Some(HitId::BrowseDir);
    }
    if BTN_RESET_DIR.contains(px, py) {
        return Some(HitId::ResetDir);
    }
    if row_hit_rect(0).contains(px, py) {
        return Some(HitId::ToggleNotify);
    }
    if row_hit_rect(1).contains(px, py) {
        return Some(HitId::ToggleKeepSel);
    }
    if row_hit_rect(2).contains(px, py) {
        return Some(HitId::ToggleCursor);
    }
    if row_hit_rect(3).contains(px, py) {
        return Some(HitId::ToggleAutostart);
    }
    if hotkey_toggle_hit().contains(px, py) {
        return Some(HitId::ToggleHotkey);
    }
    if st.cfg.hotkey_enabled && HK_BOX.contains(px, py) {
        return Some(HitId::HotkeyBox);
    }
    if FMT_PNG_BOX.contains(px, py) {
        return Some(HitId::FmtPng);
    }
    if FMT_JPG_BOX.contains(px, py) {
        return Some(HitId::FmtJpg);
    }
    if FMT_BMP_BOX.contains(px, py) {
        return Some(HitId::FmtBmp);
    }
    None
}

fn ellipsize_path(path: &str, max_chars: usize) -> String {
    if path.is_empty() {
        return "Pictures (default)".into();
    }
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= max_chars {
        return path.to_string();
    }
    let head = 14.min(max_chars / 3);
    let tail = max_chars.saturating_sub(head + 3);
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{}...{}", start, end)
}

unsafe fn pick_folder(owner: HWND) -> Option<String> {
    pick_folder_modern(owner, "Choose folder to save screenshots")
}

pub fn register_options_class(hinst: HINSTANCE) {
    unsafe {
        let cname = wide(OPTIONS_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: options_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: 0,
            hCursor: LoadCursorW(0, IDC_ARROW),
            hbrBackground: 0,
            lpszMenuName: ptr::null(),
            lpszClassName: cname.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&wc);
    }
}

pub fn show_options_dialog(
    hinst: HINSTANCE,
    owner_hwnd: HWND,
    current_cfg: Config,
    autostart: bool,
    on_apply: fn(Config, bool),
    on_close: fn(),
) {
    unsafe {
        let existing = OPT_HWND.with(|h| *h.borrow());
        if existing != 0 && IsWindow(existing) != 0 {
            SetForegroundWindow(existing);
            SetFocus(existing);
            return;
        }

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let ex_style = WS_EX_DLGMODALFRAME;
        let sys_dpi = GetDpiForSystem().max(96);
        let init_scale = (sys_dpi as f32) / 96.0;
        let mut phys_w = ((CLIENT_W as f32) * init_scale).round() as i32;
        let mut phys_h = ((CLIENT_H as f32) * init_scale).round() as i32;
        let mut wr = RECT::new(0, 0, phys_w, phys_h);
        if AdjustWindowRectExForDpi(&mut wr, style, 0, ex_style, sys_dpi) == 0 {
            AdjustWindowRectEx(&mut wr, style, 0, ex_style);
        }
        let win_w = wr.width();
        let win_h = wr.height();

        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let x = ((sw - win_w) / 2).max(0);
        let y = ((sh - win_h) / 2).max(0);

        let cname = wide(OPTIONS_CLASS);
        let title = wide("Cishoot Options");
        let hwnd = CreateWindowExW(
            ex_style,
            cname.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            win_w,
            win_h,
            owner_hwnd,
            0,
            hinst,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            on_close();
            return;
        }

        let ico_sm = create_app_icon(16);
        let ico_lg = create_app_icon(32);
        if ico_sm != 0 {
            SendMessageW(hwnd, 0x0080, 0, ico_sm); // WM_SETICON ICON_SMALL
        }
        if ico_lg != 0 {
            SendMessageW(hwnd, 0x0080, 1, ico_lg); // WM_SETICON ICON_BIG
        }

        let dark: i32 = 0; // Light titlebar to match PowerToys Light Theme
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark as *const i32) as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );

        let win_dpi = GetDpiForWindow(hwnd).max(96);
        let scale = (win_dpi as f32) / 96.0;
        if win_dpi != sys_dpi {
            phys_w = ((CLIENT_W as f32) * scale).round() as i32;
            phys_h = ((CLIENT_H as f32) * scale).round() as i32;
            let mut wr2 = RECT::new(0, 0, phys_w, phys_h);
            if AdjustWindowRectExForDpi(&mut wr2, style, 0, ex_style, win_dpi) == 0 {
                AdjustWindowRectEx(&mut wr2, style, 0, ex_style);
            }
            let x2 = ((sw - wr2.width()) / 2).max(0);
            let y2 = ((sh - wr2.height()) / 2).max(0);
            SetWindowPos(hwnd, 0, x2, y2, wr2.width(), wr2.height(), SWP_NOZORDER | SWP_NOACTIVATE);
        }

        let wdc = GetDC(hwnd);
        let bb_dc = CreateCompatibleDC(wdc);
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = phys_w;
        bmi.bmiHeader.biHeight = -phys_h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = ptr::null_mut();
        let bb_bmp = CreateDIBSection(bb_dc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        let bb_old = SelectObject(bb_dc, bb_bmp);
        ReleaseDC(hwnd, wdc);

        let mut cfg_init = current_cfg;
        cfg_init.jpeg_quality = 100;

        let init_toggles = [
            if cfg_init.show_notifications { 1.0 } else { 0.0 },
            if cfg_init.keep_selection { 1.0 } else { 0.0 },
            if cfg_init.capture_cursor { 1.0 } else { 0.0 },
            if autostart { 1.0 } else { 0.0 },
            if cfg_init.hotkey_enabled { 1.0 } else { 0.0 },
        ];

        OPT_HWND.with(|h| *h.borrow_mut() = hwnd);
        OPT_STATE.with(|s| {
            *s.borrow_mut() = Some(OptionsState {
                hwnd,
                bb_dc,
                bb_bmp,
                bb_old,
                w: phys_w,
                h: phys_h,
                scale,
                cfg: cfg_init,
                autostart,
                toggle_anim: init_toggles,
                animating: false,
                hover: None,
                recording_hotkey: false,
                on_apply,
                on_close,
            });
        });

        let _ = timeBeginPeriod(1);
        SetTimer(hwnd, TIMER_ANIM, 16, ptr::null());

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
    }
}

unsafe fn make_round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
    let mut path: *mut GpPath = ptr::null_mut();
    if GdipCreatePath(0, &mut path) != 0 || path.is_null() {
        return ptr::null_mut();
    }
    let d = (r * 2.0).min(w).min(h);
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    path
}

unsafe fn fill_round_rect(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
    let path = make_round_path(x, y, w, h, r);
    if path.is_null() { return; }
    let mut brush: *mut GpBrush = ptr::null_mut();
    if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
        GdipFillPath(g, brush, path);
        GdipDeleteBrush(brush);
    }
    GdipDeletePath(path);
}

unsafe fn stroke_round_rect(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, width: f32) {
    let path = make_round_path(x, y, w, h, r);
    if path.is_null() { return; }
    let mut pen: *mut GpPen = ptr::null_mut();
    if GdipCreatePen1(color, width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
        GdipDrawPath(g, pen, path);
        GdipDeletePen(pen);
    }
    GdipDeletePath(path);
}

unsafe fn fill_rect(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let mut brush: *mut GpBrush = ptr::null_mut();
    if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
        GdipFillRectangle(g, brush, x, y, w, h);
        GdipDeleteBrush(brush);
    }
}

unsafe fn fill_circle(g: *mut GpGraphics, x: f32, y: f32, d: f32, color: u32) {
    let mut brush: *mut GpBrush = ptr::null_mut();
    if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
        GdipFillEllipse(g, brush, x, y, d, d);
        GdipDeleteBrush(brush);
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    ((a as f32) + ((b as f32) - (a as f32)) * t).round().clamp(0.0, 255.0) as u8
}

fn lerp_color(c0: u32, c1: u32, t: f32) -> u32 {
    let a = lerp_u8((c0 >> 24) as u8, (c1 >> 24) as u8, t);
    let r = lerp_u8((c0 >> 16) as u8, (c1 >> 16) as u8, t);
    let g = lerp_u8((c0 >> 8) as u8, (c1 >> 8) as u8, t);
    let b = lerp_u8(c0 as u8, c1 as u8, t);
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

unsafe fn draw_text(
    g: *mut GpGraphics,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    size: f32,
    bold: bool,
    color: u32,
    h_align: i32,
    v_align: i32,
) {
    let fam_name = wide("Segoe UI");
    let mut fam: *mut GpFontFamily = ptr::null_mut();
    if GdipCreateFontFamilyFromName(fam_name.as_ptr(), ptr::null(), &mut fam) != 0 || fam.is_null() {
        return;
    }
    let style = if bold { FontStyleBold } else { FontStyleRegular };
    let mut font: *mut GpFont = ptr::null_mut();
    if GdipCreateFont(fam, size, style, UnitPixel, &mut font) == 0 && !font.is_null() {
        let mut fmt: *mut GpStringFormat = ptr::null_mut();
        if GdipCreateStringFormat(0, 0, &mut fmt) == 0 && !fmt.is_null() {
            GdipSetStringFormatAlign(fmt, h_align);
            GdipSetStringFormatLineAlign(fmt, v_align);
            let mut brush: *mut GpBrush = ptr::null_mut();
            if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
                let wtxt: Vec<u16> = text.encode_utf16().collect();
                let rc = RectF { x, y, width: w, height: h };
                GdipDrawString(g, wtxt.as_ptr(), wtxt.len() as i32, font, &rc, fmt, brush);
                GdipDeleteBrush(brush);
            }
            GdipDeleteStringFormat(fmt);
        }
        GdipDeleteFont(font);
    }
    GdipDeleteFontFamily(fam);
}

unsafe fn draw_toggle(g: *mut GpGraphics, box_r: RectFBox, pos: f32, hovered: bool) {
    let off_col = if hovered { 0xFF_475569 } else { COL_TOGGLE_OFF };
    let on_col = if hovered { COL_PRIMARY_HOVER } else { COL_PRIMARY };
    let track_col = lerp_color(off_col, on_col, pos.clamp(0.0, 1.0));
    fill_round_rect(g, box_r.x, box_r.y, box_r.w, box_r.h, box_r.h * 0.5, track_col);
    let kd = box_r.h - 4.0;
    let kx = box_r.x + 2.0 + (box_r.w - kd - 4.0) * pos.clamp(0.0, 1.0);
    fill_circle(g, kx, box_r.y + 2.0, kd, COL_KNOB);
}

/// Draws the Cishoot vector logo scaled to square `(x, y, s)`.
pub unsafe fn draw_app_logo(g: *mut GpGraphics, x: f32, y: f32, s: f32) {
    let rad = (s * 0.24).max(2.5);
    // Deep slate badge with electric blue hairline rim
    fill_round_rect(g, x, y, s, s, rad, 0xFF_0F172A);
    let rim_w = (s * 0.05).max(1.0);
    stroke_round_rect(g, x + rim_w * 0.5, y + rim_w * 0.5, s - rim_w, s - rim_w, rad, COL_PRIMARY, rim_w);

    let cx = x + s * 0.5;
    let cy = y + s * 0.5;

    // Subtle aperture ring
    let ring_d = s * 0.42;
    let mut ring_pen: *mut GpPen = ptr::null_mut();
    if GdipCreatePen1(0xCC_2563EB, (s * 0.055).max(1.0), UnitPixel, &mut ring_pen) == 0 && !ring_pen.is_null() {
        GdipDrawEllipse(g, ring_pen, cx - ring_d * 0.5, cy - ring_d * 0.5, ring_d, ring_d);
        GdipDeletePen(ring_pen);
    }

    // Crisp viewfinder brackets
    let mut pen: *mut GpPen = ptr::null_mut();
    let sw = (s * 0.072).max(1.2);
    if GdipCreatePen1(0xFF_FFFFFF, sw, UnitPixel, &mut pen) == 0 && !pen.is_null() {
        GdipSetPenStartCap(pen, LineCapRound);
        GdipSetPenEndCap(pen, LineCapRound);
        let r = s * 0.27;
        let k = s * 0.13;
        GdipDrawLine(g, pen, cx - r, cy - r, cx - r + k, cy - r);
        GdipDrawLine(g, pen, cx - r, cy - r, cx - r, cy - r + k);
        GdipDrawLine(g, pen, cx + r, cy - r, cx + r - k, cy - r);
        GdipDrawLine(g, pen, cx + r, cy - r, cx + r, cy - r + k);
        GdipDrawLine(g, pen, cx - r, cy + r, cx - r + k, cy + r);
        GdipDrawLine(g, pen, cx - r, cy + r, cx - r, cy + r - k);
        GdipDrawLine(g, pen, cx + r, cy + r, cx + r - k, cy + r);
        GdipDrawLine(g, pen, cx + r, cy + r, cx + r, cy + r - k);
        GdipDeletePen(pen);
    }

    // Luminous cyan focal lens dot + tiny specular highlight
    let dot_d = (s * 0.17).max(2.5);
    fill_circle(g, cx - dot_d * 0.5, cy - dot_d * 0.5, dot_d, COL_ACCENT);
    let spec_d = (dot_d * 0.34).max(1.0);
    fill_circle(g, cx - dot_d * 0.22, cy - dot_d * 0.22, spec_d, 0xCC_FFFFFF);
}

/// Renders the anti-aliased Cishoot vector logo into an HICON of `size x size`.
pub unsafe fn create_app_icon(size: i32) -> HICON {
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = size;
    bmi.bmiHeader.biHeight = -size;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits_ptr: *mut c_void = ptr::null_mut();
    let wdc = GetDC(0);
    let dc = CreateCompatibleDC(wdc);
    let hbm_color = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, 0, 0);
    ReleaseDC(0, wdc);
    if hbm_color == 0 || bits_ptr.is_null() {
        DeleteDC(dc);
        return 0;
    }

    let old = SelectObject(dc, hbm_color);
    let mut g: *mut GpGraphics = ptr::null_mut();
    if GdipCreateFromHDC(dc, &mut g) == 0 && !g.is_null() {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        let pad = (size as f32 * 0.04).max(0.5);
        draw_app_logo(g, pad, pad, (size as f32) - pad * 2.0);
        GdipDeleteGraphics(g);
    }
    SelectObject(dc, old);
    DeleteDC(dc);

    let mask_stride = (((size + 31) / 32) * 4) as usize;
    let mask_bytes = vec![0u8; mask_stride * (size as usize)];
    let hbm_mask = CreateBitmap(size, size, 1, 1, mask_bytes.as_ptr() as *const c_void);

    let info = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let icon = CreateIconIndirect(&info);
    DeleteObject(hbm_color);
    DeleteObject(hbm_mask);
    icon
}

unsafe fn paint_options(st: &OptionsState, hdc: HDC) {
    let mut g: *mut GpGraphics = ptr::null_mut();
    if GdipCreateFromHDC(st.bb_dc, &mut g) != 0 || g.is_null() {
        return;
    }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetTextRenderingHint(g, TextRenderingHintClearTypeGridFit);
    if (st.scale - 1.0).abs() > 0.01 {
        GdipScaleWorldTransform(g, st.scale, st.scale, MATRIX_ORDER_PREPEND);
    }

    // Background
    fill_rect(g, 0.0, 0.0, CLIENT_W as f32, CLIENT_H as f32, COL_BG);

    // Left PowerToys-style sidebar rail (180px wide)
    let nav_w = 180.0;
    fill_rect(g, 0.0, 0.0, nav_w, CLIENT_H as f32, COL_BG);
    fill_rect(g, nav_w - 1.0, 0.0, 1.0, CLIENT_H as f32, COL_CARD_BORDER);

    // Sidebar brand header
    draw_app_logo(g, 18.0, 18.0, 30.0);
    draw_text(g, "Cishoot", 56.0, 17.0, 116.0, 18.0, 14.5, true, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);
    draw_text(g, "Settings", 56.0, 34.0, 116.0, 14.0, 11.0, false, COL_TEXT_MUTED, StringAlignmentNear, StringAlignmentCenter);

    // Sidebar nav items (visual PowerToys-style navigation)
    let nav_items = ["General", "Shortcuts", "Save Location"];
    for (i, label) in nav_items.iter().enumerate() {
        let ny = 72.0 + (i as f32) * 38.0;
        if i == 0 {
            fill_round_rect(g, 10.0, ny, nav_w - 20.0, 32.0, 5.0, COL_NAV_ACTIVE);
            fill_round_rect(g, 10.0, ny + 8.0, 3.0, 16.0, 1.5, COL_PRIMARY);
        }
        draw_text(g, label, 24.0, ny, nav_w - 36.0, 32.0, 13.0, i == 0, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);
    }

    // Content header
    draw_text(g, "Home", 204.0, 18.0, 240.0, 28.0, 21.0, true, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);
    fill_round_rect(g, 558.0, 21.0, 98.0, 22.0, 11.0, COL_SUCCESS_BG);
    draw_text(g, "MAX QUALITY", 558.0, 21.0, 98.0, 22.0, 10.0, true, COL_SUCCESS_TEXT, StringAlignmentCenter, StringAlignmentCenter);

    // --- Section 1: GENERAL ---
    draw_text(g, "GENERAL", CARD_X + 2.0, GENERAL_Y - 19.0, 200.0, 14.0, 10.5, true, COL_TEXT_MUTED, StringAlignmentNear, StringAlignmentCenter);
    fill_round_rect(g, CARD_X, GENERAL_Y, CARD_W, GENERAL_H, 10.0, COL_CARD);
    stroke_round_rect(g, CARD_X, GENERAL_Y, CARD_W, GENERAL_H, 10.0, COL_CARD_BORDER, 1.0);

    let general_rows: [(&str, HitId); 4] = [
        ("Show notifications about copying and saving", HitId::ToggleNotify),
        ("Keep the selected area position", HitId::ToggleKeepSel),
        ("Capture mouse cursor in screenshots", HitId::ToggleCursor),
        ("Start Cishoot with Windows", HitId::ToggleAutostart),
    ];
    for (i, (label, id)) in general_rows.iter().enumerate() {
        let hovered = st.hover == Some(*id);
        let ry = GENERAL_Y + (i as f32) * ROW_H;
        if hovered {
            let hr = row_hit_rect(i);
            fill_round_rect(g, hr.x, hr.y, hr.w, hr.h, 6.0, COL_CONTROL_HOVER);
        }
        draw_text(g, label, CARD_X + 18.0, ry, 348.0, ROW_H, 13.0, false, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);
        draw_toggle(g, row_toggle_rect(i), st.toggle_anim[i], hovered);
        if i < 3 {
            fill_rect(g, CARD_X + 16.0, ry + ROW_H - 1.0, CARD_W - 32.0, 1.0, COL_DIVIDER);
        }
    }

    // --- Section 2: HOTKEY ---
    draw_text(g, "GLOBAL HOTKEY", CARD_X + 2.0, HOTKEY_Y - 19.0, 200.0, 14.0, 10.5, true, COL_TEXT_MUTED, StringAlignmentNear, StringAlignmentCenter);
    fill_round_rect(g, CARD_X, HOTKEY_Y, CARD_W, HOTKEY_H, 10.0, COL_CARD);
    stroke_round_rect(g, CARD_X, HOTKEY_Y, CARD_W, HOTKEY_H, 10.0, COL_CARD_BORDER, 1.0);

    let hk_tog_hover = st.hover == Some(HitId::ToggleHotkey);
    draw_toggle(g, hotkey_toggle_rect(), st.toggle_anim[4], hk_tog_hover);
    draw_text(g, "Enable capture shortcut", CARD_X + 64.0, HOTKEY_Y, 190.0, HOTKEY_H, 13.0, false, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);

    let hk_box_hover = st.hover == Some(HitId::HotkeyBox);
    let hk_bg = if !st.cfg.hotkey_enabled {
        0xFF_EFEFEF
    } else if hk_box_hover && !st.recording_hotkey {
        COL_CONTROL_HOVER
    } else {
        COL_CONTROL
    };
    let hk_border = if st.recording_hotkey {
        COL_ACCENT
    } else if hk_box_hover && st.cfg.hotkey_enabled {
        0xFF_999999
    } else {
        COL_CARD_BORDER
    };
    fill_round_rect(g, HK_BOX.x, HK_BOX.y, HK_BOX.w, HK_BOX.h, 7.0, hk_bg);
    stroke_round_rect(g, HK_BOX.x, HK_BOX.y, HK_BOX.w, HK_BOX.h, 7.0, hk_border, if st.recording_hotkey { 1.8 } else { 1.0 });

    let hk_text = if st.recording_hotkey {
        "Press any key...".to_string()
    } else {
        format_hotkey(st.cfg.hotkey_mods, st.cfg.hotkey_vk)
    };
    let hk_fg = if !st.cfg.hotkey_enabled {
        COL_TEXT_DIM
    } else if st.recording_hotkey {
        COL_ACCENT
    } else {
        COL_TEXT
    };
    draw_text(g, &hk_text, HK_BOX.x, HK_BOX.y, HK_BOX.w, HK_BOX.h, 12.5, true, hk_fg, StringAlignmentCenter, StringAlignmentCenter);

    // --- Section 3: SAVE LOCATION ---
    draw_text(g, "SAVE LOCATION", CARD_X + 2.0, SAVEDIR_Y - 19.0, 200.0, 14.0, 10.5, true, COL_TEXT_MUTED, StringAlignmentNear, StringAlignmentCenter);
    fill_round_rect(g, CARD_X, SAVEDIR_Y, CARD_W, SAVEDIR_H, 10.0, COL_CARD);
    stroke_round_rect(g, CARD_X, SAVEDIR_Y, CARD_W, SAVEDIR_H, 10.0, COL_CARD_BORDER, 1.0);

    fill_round_rect(g, PATH_BOX.x, PATH_BOX.y, PATH_BOX.w, PATH_BOX.h, 7.0, COL_CONTROL);
    stroke_round_rect(g, PATH_BOX.x, PATH_BOX.y, PATH_BOX.w, PATH_BOX.h, 7.0, COL_CARD_BORDER, 1.0);
    let shown_dir = ellipsize_path(&st.cfg.save_dir, 34);
    draw_text(g, &shown_dir, PATH_BOX.x + 12.0, PATH_BOX.y, PATH_BOX.w - 18.0, PATH_BOX.h, 12.0, false, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);

    let rs_hover = st.hover == Some(HitId::ResetDir);
    let rs_bg = if rs_hover { COL_CONTROL_HOVER } else { COL_CONTROL };
    fill_round_rect(g, BTN_RESET_DIR.x, BTN_RESET_DIR.y, BTN_RESET_DIR.w, BTN_RESET_DIR.h, 5.0, rs_bg);
    stroke_round_rect(g, BTN_RESET_DIR.x, BTN_RESET_DIR.y, BTN_RESET_DIR.w, BTN_RESET_DIR.h, 5.0, COL_CARD_BORDER, 1.0);
    draw_text(g, "Reset", BTN_RESET_DIR.x, BTN_RESET_DIR.y, BTN_RESET_DIR.w, BTN_RESET_DIR.h, 11.5, false, COL_TEXT_MUTED, StringAlignmentCenter, StringAlignmentCenter);

    let br_hover = st.hover == Some(HitId::BrowseDir);
    let br_bg = if br_hover { COL_CONTROL_HOVER } else { COL_CONTROL };
    let br_border = if br_hover { COL_ACCENT } else { COL_CARD_BORDER };
    fill_round_rect(g, BTN_BROWSE.x, BTN_BROWSE.y, BTN_BROWSE.w, BTN_BROWSE.h, 7.0, br_bg);
    stroke_round_rect(g, BTN_BROWSE.x, BTN_BROWSE.y, BTN_BROWSE.w, BTN_BROWSE.h, 7.0, br_border, 1.0);
    draw_text(g, "Browse...", BTN_BROWSE.x, BTN_BROWSE.y, BTN_BROWSE.w, BTN_BROWSE.h, 12.0, true, COL_TEXT, StringAlignmentCenter, StringAlignmentCenter);

    let next_name = next_screenshot_name(&st.cfg.save_dir, st.cfg.save_format.ext());
    let preview = format!("Next file: {}  (sequential numbering)", next_name);
    draw_text(g, &preview, PATH_BOX.x + 2.0, PATH_BOX.y + PATH_BOX.h + 7.0, CARD_W - 36.0, 18.0, 11.5, false, COL_ACCENT, StringAlignmentNear, StringAlignmentCenter);

    // --- Section 4: SAVE FORMAT ---
    draw_text(g, "SAVE FORMAT", CARD_X + 2.0, FORMAT_Y - 19.0, 200.0, 14.0, 10.5, true, COL_TEXT_MUTED, StringAlignmentNear, StringAlignmentCenter);
    fill_round_rect(g, CARD_X, FORMAT_Y, CARD_W, FORMAT_H, 10.0, COL_CARD);
    stroke_round_rect(g, CARD_X, FORMAT_Y, CARD_W, FORMAT_H, 10.0, COL_CARD_BORDER, 1.0);

    draw_text(g, "Default format (100% quality)", CARD_X + 18.0, FORMAT_Y, 225.0, FORMAT_H, 12.5, false, COL_TEXT, StringAlignmentNear, StringAlignmentCenter);

    // Segmented control
    fill_round_rect(g, FMT_PNG_BOX.x - 3.0, FMT_PNG_BOX.y - 3.0, 182.0, 34.0, 7.0, COL_CONTROL);
    stroke_round_rect(g, FMT_PNG_BOX.x - 3.0, FMT_PNG_BOX.y - 3.0, 182.0, 34.0, 7.0, COL_CARD_BORDER, 1.0);
    let is_png = st.cfg.save_format == SaveFormat::Png;
    let is_jpg = st.cfg.save_format == SaveFormat::Jpeg;
    let is_bmp = st.cfg.save_format == SaveFormat::Bmp;
    if is_png {
        fill_round_rect(g, FMT_PNG_BOX.x, FMT_PNG_BOX.y, FMT_PNG_BOX.w, FMT_PNG_BOX.h, 5.0, COL_PRIMARY);
    } else if st.hover == Some(HitId::FmtPng) {
        fill_round_rect(g, FMT_PNG_BOX.x, FMT_PNG_BOX.y, FMT_PNG_BOX.w, FMT_PNG_BOX.h, 5.0, COL_CONTROL_HOVER);
    }
    if is_jpg {
        fill_round_rect(g, FMT_JPG_BOX.x, FMT_JPG_BOX.y, FMT_JPG_BOX.w, FMT_JPG_BOX.h, 5.0, COL_PRIMARY);
    } else if st.hover == Some(HitId::FmtJpg) {
        fill_round_rect(g, FMT_JPG_BOX.x, FMT_JPG_BOX.y, FMT_JPG_BOX.w, FMT_JPG_BOX.h, 5.0, COL_CONTROL_HOVER);
    }
    if is_bmp {
        fill_round_rect(g, FMT_BMP_BOX.x, FMT_BMP_BOX.y, FMT_BMP_BOX.w, FMT_BMP_BOX.h, 5.0, COL_PRIMARY);
    } else if st.hover == Some(HitId::FmtBmp) {
        fill_round_rect(g, FMT_BMP_BOX.x, FMT_BMP_BOX.y, FMT_BMP_BOX.w, FMT_BMP_BOX.h, 5.0, COL_CONTROL_HOVER);
    }
    draw_text(g, "PNG", FMT_PNG_BOX.x, FMT_PNG_BOX.y, FMT_PNG_BOX.w, FMT_PNG_BOX.h, 12.0, true, if is_png { 0xFF_FFFFFF } else { COL_TEXT_MUTED }, StringAlignmentCenter, StringAlignmentCenter);
    draw_text(g, "JPEG", FMT_JPG_BOX.x, FMT_JPG_BOX.y, FMT_JPG_BOX.w, FMT_JPG_BOX.h, 12.0, true, if is_jpg { 0xFF_FFFFFF } else { COL_TEXT_MUTED }, StringAlignmentCenter, StringAlignmentCenter);
    draw_text(g, "BMP", FMT_BMP_BOX.x, FMT_BMP_BOX.y, FMT_BMP_BOX.w, FMT_BMP_BOX.h, 12.0, true, if is_bmp { 0xFF_FFFFFF } else { COL_TEXT_MUTED }, StringAlignmentCenter, StringAlignmentCenter);

    // --- Footer Buttons (>= 10px gap) ---
    let cancel_bg = if st.hover == Some(HitId::BtnCancel) { COL_CONTROL_HOVER } else { COL_CARD };
    fill_round_rect(g, BTN_CANCEL.x, BTN_CANCEL.y, BTN_CANCEL.w, BTN_CANCEL.h, 7.0, cancel_bg);
    stroke_round_rect(g, BTN_CANCEL.x, BTN_CANCEL.y, BTN_CANCEL.w, BTN_CANCEL.h, 7.0, COL_CARD_BORDER, 1.0);
    draw_text(g, "Cancel", BTN_CANCEL.x, BTN_CANCEL.y, BTN_CANCEL.w, BTN_CANCEL.h, 12.5, false, COL_TEXT, StringAlignmentCenter, StringAlignmentCenter);

    let save_bg = if st.hover == Some(HitId::BtnSave) { COL_PRIMARY_HOVER } else { COL_PRIMARY };
    fill_round_rect(g, BTN_SAVE.x, BTN_SAVE.y, BTN_SAVE.w, BTN_SAVE.h, 7.0, save_bg);
    draw_text(g, "Save", BTN_SAVE.x, BTN_SAVE.y, BTN_SAVE.w, BTN_SAVE.h, 12.5, true, 0xFF_FFFFFF, StringAlignmentCenter, StringAlignmentCenter);

    GdipDeleteGraphics(g);
    BitBlt(hdc, 0, 0, st.w, st.h, st.bb_dc, 0, 0, SRCCOPY);
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(
        vk,
        0x10 | 0x11 | 0x12 | 0x5B | 0x5C | VK_LSHIFT | VK_RSHIFT | VK_LCONTROL | VK_RCONTROL | VK_LMENU | VK_RMENU
    )
}

unsafe fn capture_hotkey_key(vk: u32) {
    let mut mods = 0u32;
    if (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0 { mods |= MOD_CONTROL; }
    if (GetKeyState(VK_MENU) as u16 & 0x8000) != 0 { mods |= MOD_ALT; }
    if (GetKeyState(VK_SHIFT) as u16 & 0x8000) != 0 { mods |= MOD_SHIFT; }
    if ((GetKeyState(VK_LWIN) as u16 & 0x8000) != 0) || ((GetKeyState(VK_RWIN) as u16 & 0x8000) != 0) {
        mods |= MOD_WIN;
    }

    OPT_STATE.with(|s| {
        if let Ok(mut b) = s.try_borrow_mut() {
            if let Some(st) = b.as_mut() {
                st.cfg.hotkey_mods = mods;
                st.cfg.hotkey_vk = vk;
                st.recording_hotkey = false;
                InvalidateRect(st.hwnd, ptr::null(), 0);
            }
        }
    });
}

unsafe fn do_save_and_close() {
    let payload = OPT_STATE.with(|s| {
        let b = s.try_borrow().ok()?;
        let st = b.as_ref()?;
        let mut cfg = st.cfg.clone();
        cfg.jpeg_quality = 100;
        Some((st.hwnd, st.on_apply, cfg, st.autostart))
    });
    if let Some((hwnd, on_apply, cfg, autostart)) = payload {
        on_apply(cfg, autostart);
        DestroyWindow(hwnd);
    }
}

fn loword_i32(lp: LPARAM) -> i32 {
    (lp & 0xFFFF) as u16 as i16 as i32
}
fn hiword_i32(lp: LPARAM) -> i32 {
    ((lp >> 16) & 0xFFFF) as u16 as i16 as i32
}

unsafe extern "system" fn options_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            OPT_STATE.with(|s| {
                if let Ok(b) = s.try_borrow() {
                    if let Some(st) = b.as_ref() {
                        paint_options(st, hdc);
                    }
                }
            });
            EndPaint(hwnd, &ps);
            0
        }
        WM_TIMER => {
            if wparam == TIMER_ANIM {
                let need_repaint = OPT_STATE.with(|s| {
                    let Ok(mut b) = s.try_borrow_mut() else { return false };
                    let Some(st) = b.as_mut() else { return false };
                    if !st.animating {
                        return false;
                    }
                    let targets = toggle_targets(st);
                    let mut still = false;
                    for i in 0..5 {
                        let diff = targets[i] - st.toggle_anim[i];
                        if diff.abs() > 0.01 {
                            st.toggle_anim[i] += diff * 0.34;
                            still = true;
                        } else {
                            st.toggle_anim[i] = targets[i];
                        }
                    }
                    st.animating = still;
                    true
                });
                if need_repaint {
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_SETCURSOR => {
            let pointer = OPT_STATE.with(|s| {
                s.try_borrow()
                    .ok()
                    .and_then(|b| b.as_ref().map(|st| st.hover.is_some()))
                    .unwrap_or(false)
            });
            SetCursor(LoadCursorW(0, if pointer { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_MOUSEMOVE => {
            let raw_x = loword_i32(lparam) as f32;
            let raw_y = hiword_i32(lparam) as f32;
            let changed = OPT_STATE.with(|s| {
                let Ok(mut b) = s.try_borrow_mut() else { return false };
                let Some(st) = b.as_mut() else { return false };
                let inv = if st.scale > 0.0 { 1.0 / st.scale } else { 1.0 };
                let next = hit_test(st, raw_x * inv, raw_y * inv);
                if next != st.hover {
                    st.hover = next;
                    return true;
                }
                false
            });
            if changed {
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let raw_x = loword_i32(lparam) as f32;
            let raw_y = hiword_i32(lparam) as f32;

            enum ClickAction {
                None,
                Repaint,
                BrowseDir,
                Cancel,
                Save,
            }

            let action = OPT_STATE.with(|s| {
                let Ok(mut b) = s.try_borrow_mut() else { return ClickAction::None };
                let Some(st) = b.as_mut() else { return ClickAction::None };
                let inv = if st.scale > 0.0 { 1.0 / st.scale } else { 1.0 };
                let hit = hit_test(st, raw_x * inv, raw_y * inv);

                if hit != Some(HitId::HotkeyBox) && st.recording_hotkey {
                    st.recording_hotkey = false;
                }

                match hit {
                    Some(HitId::ToggleNotify) => {
                        st.cfg.show_notifications = !st.cfg.show_notifications;
                        st.animating = true;
                        ClickAction::Repaint
                    }
                    Some(HitId::ToggleKeepSel) => {
                        st.cfg.keep_selection = !st.cfg.keep_selection;
                        st.animating = true;
                        ClickAction::Repaint
                    }
                    Some(HitId::ToggleCursor) => {
                        st.cfg.capture_cursor = !st.cfg.capture_cursor;
                        st.animating = true;
                        ClickAction::Repaint
                    }
                    Some(HitId::ToggleAutostart) => {
                        st.autostart = !st.autostart;
                        st.animating = true;
                        ClickAction::Repaint
                    }
                    Some(HitId::ToggleHotkey) => {
                        st.cfg.hotkey_enabled = !st.cfg.hotkey_enabled;
                        st.animating = true;
                        ClickAction::Repaint
                    }
                    Some(HitId::HotkeyBox) => {
                        st.recording_hotkey = !st.recording_hotkey;
                        ClickAction::Repaint
                    }
                    Some(HitId::BrowseDir) => ClickAction::BrowseDir,
                    Some(HitId::ResetDir) => {
                        st.cfg.save_dir = default_save_dir();
                        ClickAction::Repaint
                    }
                    Some(HitId::FmtPng) => {
                        st.cfg.save_format = SaveFormat::Png;
                        ClickAction::Repaint
                    }
                    Some(HitId::FmtJpg) => {
                        st.cfg.save_format = SaveFormat::Jpeg;
                        ClickAction::Repaint
                    }
                    Some(HitId::FmtBmp) => {
                        st.cfg.save_format = SaveFormat::Bmp;
                        ClickAction::Repaint
                    }
                    Some(HitId::BtnCancel) => ClickAction::Cancel,
                    Some(HitId::BtnSave) => ClickAction::Save,
                    None => ClickAction::Repaint,
                }
            });

            match action {
                ClickAction::Repaint => {
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
                ClickAction::BrowseDir => {
                    if let Some(dir) = pick_folder(hwnd) {
                        OPT_STATE.with(|s| {
                            if let Ok(mut b) = s.try_borrow_mut() {
                                if let Some(st) = b.as_mut() {
                                    st.cfg.save_dir = dir;
                                }
                            }
                        });
                        InvalidateRect(hwnd, ptr::null(), 0);
                    }
                    SetFocus(hwnd);
                }
                ClickAction::Cancel => {
                    DestroyWindow(hwnd);
                }
                ClickAction::Save => {
                    do_save_and_close();
                }
                ClickAction::None => {}
            }
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = wparam as u32;
            let recording = OPT_STATE.with(|s| {
                s.try_borrow()
                    .ok()
                    .and_then(|b| b.as_ref().map(|st| st.recording_hotkey))
                    .unwrap_or(false)
            });
            if recording {
                if vk == VK_ESCAPE as u32 {
                    OPT_STATE.with(|s| {
                        if let Ok(mut b) = s.try_borrow_mut() {
                            if let Some(st) = b.as_mut() {
                                st.recording_hotkey = false;
                            }
                        }
                    });
                    InvalidateRect(hwnd, ptr::null(), 0);
                    return 0;
                }
                if is_modifier_vk(vk) {
                    return 0;
                }
                capture_hotkey_key(vk);
                return 0;
            }
            if vk == VK_ESCAPE as u32 {
                DestroyWindow(hwnd);
                return 0;
            }
            if vk == VK_RETURN as u32 {
                do_save_and_close();
                return 0;
            }
            0
        }
        WM_KEYUP if wparam as u32 == VK_SNAPSHOT => {
            let recording = OPT_STATE.with(|s| {
                s.try_borrow()
                    .ok()
                    .and_then(|b| b.as_ref().map(|st| st.recording_hotkey))
                    .unwrap_or(false)
            });
            if recording {
                capture_hotkey_key(VK_SNAPSHOT);
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ANIM);
            let _ = timeEndPeriod(1);
            OPT_HWND.with(|h| *h.borrow_mut() = 0);
            let taken = OPT_STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut b| b.take()));
            if let Some(st) = taken {
                if st.bb_dc != 0 {
                    if st.bb_old != 0 { SelectObject(st.bb_dc, st.bb_old); }
                    if st.bb_bmp != 0 { DeleteObject(st.bb_bmp); }
                    DeleteDC(st.bb_dc);
                }
                (st.on_close)();
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
