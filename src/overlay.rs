use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::ptr;
use std::time::{Duration, Instant};

use crate::capture::{render_annotations, save_bgra_to_file_with_quality, Annotation, DesktopCapture};
use crate::clipboard::copy_bgra_reliable;
use crate::config::SaveFormat;
use crate::win32::*;

pub struct CaptureOptions {
    pub capture_cursor: bool,
    pub initial_sel: Option<RECT>,
    pub save_format: SaveFormat,
    pub jpeg_quality: u8,
    pub save_dir: String,
    pub draw_color: u32,
    pub on_selection_saved: fn(RECT),
    pub on_color_changed: fn(u32),
}

const OVERLAY_CLASS: &str = "Cishoot.Overlay";
const ID_TEXT_EDIT: isize = 5001;
const TIMER_FRAME: usize = 1;
const FRAME_MS: u32 = 16; // ~60 FPS pacing

const PALETTE: &[u32] = &[
    0xFFFF_3B30, // Red
    0xFFFF_CC00, // Yellow
    0xFF34_C759, // Green
    0xFF32_ADE6, // Cyan
    0xFF00_7AFF, // Blue
    0xFFAF_52DE, // Magenta
    0xFFFF_FFFF, // White
    0xFF1C_1C1E, // Black
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Select,
    Pen,
    Line,
    Arrow,
    Rect,
    Marker,
    Text,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    Selecting,
    Moving,
    ResizeNW,
    ResizeN,
    ResizeNE,
    ResizeE,
    ResizeSE,
    ResizeS,
    ResizeSW,
    ResizeW,
    Drawing,
}

#[derive(Clone, Copy)]
struct ToolbarButton {
    rect: RECT,
    kind: ButtonKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Tool(Tool),
    Color,
    Undo,
    Copy,
    Save,
    Close,
}

struct OverlayState {
    hwnd: HWND,
    owner_hwnd: HWND,
    capture: DesktopCapture,
    sel: Option<RECT>,
    drag: DragMode,
    drag_start: (i32, i32),
    sel_origin: RECT,
    tool: Tool,
    custom_color: u32,
    color_picker_open: bool,
    color_picker_anim: f32,
    color_hover: Option<usize>,
    annotations: Vec<Annotation>,
    ann_anim: Vec<f32>,
    active_ann: Option<Annotation>,
    buttons: Vec<ToolbarButton>,
    hover_btn: Option<usize>,
    hover_anim: [f32; 16],
    ui_reveal: f32,
    dash_offset: f32,
    last_frame: Instant,
    last_paint: Instant,
    text_edit: HWND,
    text_pos: (f32, f32),
    text_font: HFONT,
    pill_fam: *mut GpFontFamily,
    pill_font: *mut GpFont,
    pill_fmt: *mut GpStringFormat,
    bb_dc: HDC,
    bb_bmp: HBITMAP,
    bb_old: HGDIOBJ,
    src_dc: HDC,
    src_old: HGDIOBJ,
    dirty_pending: bool,
    dirty_rect: Option<RECT>,
    prev_ui_rect: Option<RECT>,
    save_format: SaveFormat,
    _jpeg_quality: u8,
    save_dir: String,
    on_selection_saved: fn(RECT),
    on_color_changed: fn(u32),
    on_notify: fn(String, String, u32),
    closing: bool,
}

thread_local! {
    static STATE: RefCell<Option<OverlayState>> = const { RefCell::new(None) };
    static OVERLAY_OPEN: Cell<bool> = const { Cell::new(false) };
}

pub fn register_overlay_class(hinst: HINSTANCE) {
    unsafe {
        let cname = wide(OVERLAY_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: overlay_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: 0,
            hCursor: LoadCursorW(0, IDC_CROSS),
            hbrBackground: 0,
            lpszMenuName: ptr::null(),
            lpszClassName: cname.as_ptr(),
            hIconSm: 0,
        };
        RegisterClassExW(&wc);
    }
}

pub fn is_overlay_open() -> bool {
    OVERLAY_OPEN.with(|f| f.get())
}

pub fn start_capture_overlay(
    hinst: HINSTANCE,
    owner_hwnd: HWND,
    opts: CaptureOptions,
    on_notify: fn(String, String, u32),
) {
    unsafe {
        if is_overlay_open() {
            return;
        }
        let capture = match DesktopCapture::capture_virtual_screen(opts.capture_cursor) {
            Ok(c) => c,
            Err(e) => {
                on_notify("Cishoot error".into(), e, NIIF_ERROR);
                return;
            }
        };

        let vx = capture.vx;
        let vy = capture.vy;
        let vw = capture.width;
        let vh = capture.height;

        let cname = wide(OVERLAY_CLASS);
        let title = wide("Cishoot");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            cname.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            vx,
            vy,
            vw,
            vh,
            0,
            0,
            hinst,
            ptr::null_mut(),
        );
        if hwnd == 0 {
            on_notify("Cishoot error".into(), "CreateWindowExW failed".into(), NIIF_ERROR);
            return;
        }

        // Allocate persistent double buffer & reusable source DC covering virtual screen
        let wdc = GetDC(hwnd);
        let bb_dc = CreateCompatibleDC(wdc);
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = vw;
        bmi.bmiHeader.biHeight = -vh;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = ptr::null_mut();
        let bb_bmp = CreateDIBSection(bb_dc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        let bb_old = SelectObject(bb_dc, bb_bmp);
        let src_dc = CreateCompatibleDC(bb_dc);
        let src_old = SelectObject(src_dc, capture.hbmp_dim);
        ReleaseDC(hwnd, wdc);

        let font_name = wide("Segoe UI");
        let text_font = CreateFontW(
            -20, 0, 0, 0, FW_BOLD, 0, 0, 0,
            DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0,
            font_name.as_ptr(),
        );

        let mut pill_fam: *mut GpFontFamily = ptr::null_mut();
        let mut pill_font: *mut GpFont = ptr::null_mut();
        let mut pill_fmt: *mut GpStringFormat = ptr::null_mut();
        if GdipCreateFontFamilyFromName(font_name.as_ptr(), ptr::null(), &mut pill_fam) == 0 && !pill_fam.is_null() {
            let _ = GdipCreateFont(pill_fam, 11.5, FontStyleBold, UnitPixel, &mut pill_font);
        }
        if GdipCreateStringFormat(0, 0, &mut pill_fmt) == 0 && !pill_fmt.is_null() {
            GdipSetStringFormatAlign(pill_fmt, StringAlignmentCenter);
            GdipSetStringFormatLineAlign(pill_fmt, StringAlignmentCenter);
        }

        let clamped_sel = opts.initial_sel.and_then(|r| {
            let n = r.normalized();
            let clamped = RECT::new(
                n.left.clamp(0, vw),
                n.top.clamp(0, vh),
                n.right.clamp(0, vw),
                n.bottom.clamp(0, vh),
            );
            if clamped.width() >= 4 && clamped.height() >= 4 {
                Some(clamped)
            } else {
                None
            }
        });

        let now = Instant::now();

        STATE.with(|s| {
            *s.borrow_mut() = Some(OverlayState {
                hwnd,
                owner_hwnd,
                capture,
                sel: clamped_sel,
                drag: DragMode::None,
                drag_start: (0, 0),
                sel_origin: RECT::default(),
                tool: Tool::Select,
                custom_color: opts.draw_color,
                color_picker_open: false,
                color_picker_anim: 0.0,
                color_hover: None,
                annotations: Vec::new(),
                ann_anim: Vec::new(),
                active_ann: None,
                buttons: Vec::new(),
                hover_btn: None,
                hover_anim: [0.0; 16],
                ui_reveal: 0.0,
                dash_offset: 0.0,
                last_frame: now,
                last_paint: now,
                text_edit: 0,
                text_pos: (0.0, 0.0),
                text_font,
                pill_fam,
                pill_font,
                pill_fmt,
                bb_dc,
                bb_bmp,
                bb_old,
                src_dc,
                src_old,
                dirty_pending: false,
                dirty_rect: None,
                prev_ui_rect: None,
                save_format: opts.save_format,
                _jpeg_quality: opts.jpeg_quality,
                save_dir: opts.save_dir,
                on_selection_saved: opts.on_selection_saved,
                on_color_changed: opts.on_color_changed,
                on_notify,
                closing: false,
            });
        });
        OVERLAY_OPEN.with(|f| f.set(true));

        let _ = timeBeginPeriod(1);
        SetTimer(hwnd, TIMER_FRAME, FRAME_MS, ptr::null());
        ShowWindow(hwnd, SW_SHOW);
        SetWindowPos(hwnd, HWND_TOPMOST, vx, vy, vw, vh, SWP_SHOWWINDOW);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        UpdateWindow(hwnd);
    }
}

unsafe fn close_overlay() {
    OVERLAY_OPEN.with(|f| f.set(false));
    let taken = STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut b| b.take()));
    if let Some(mut st) = taken {
        st.closing = true;
        KillTimer(st.hwnd, TIMER_FRAME);
        let _ = timeEndPeriod(1);
        if st.text_edit != 0 {
            DestroyWindow(st.text_edit);
            st.text_edit = 0;
        }
        if st.text_font != 0 {
            DeleteObject(st.text_font);
        }
        if !st.pill_fmt.is_null() {
            GdipDeleteStringFormat(st.pill_fmt);
        }
        if !st.pill_font.is_null() {
            GdipDeleteFont(st.pill_font);
        }
        if !st.pill_fam.is_null() {
            GdipDeleteFontFamily(st.pill_fam);
        }
        if st.src_dc != 0 {
            if st.src_old != 0 {
                SelectObject(st.src_dc, st.src_old);
            }
            DeleteDC(st.src_dc);
        }
        if st.bb_dc != 0 {
            if st.bb_old != 0 {
                SelectObject(st.bb_dc, st.bb_old);
            }
            if st.bb_bmp != 0 {
                DeleteObject(st.bb_bmp);
            }
            DeleteDC(st.bb_dc);
        }
        ShowWindow(st.hwnd, SW_HIDE);
        DestroyWindow(st.hwnd);
    }
}

fn union_rect(a: RECT, b: RECT) -> RECT {
    RECT::new(
        a.left.min(b.left),
        a.top.min(b.top),
        a.right.max(b.right),
        a.bottom.max(b.bottom),
    )
}

fn clamp_rect(r: RECT, vw: i32, vh: i32) -> RECT {
    RECT::new(
        r.left.clamp(0, vw),
        r.top.clamp(0, vh),
        r.right.clamp(0, vw),
        r.bottom.clamp(0, vh),
    )
}

fn inflate_rect(r: RECT, pad: i32) -> RECT {
    RECT::new(r.left - pad, r.top - pad, r.right + pad, r.bottom + pad)
}

fn annotation_bounds(ann: &Annotation) -> Option<RECT> {
    match ann {
        Annotation::Pen { points, width, .. } | Annotation::Marker { points, width, .. } => {
            let &(fx, fy) = points.first()?;
            let (mut min_x, mut max_x, mut min_y, mut max_y) = (fx, fx, fy, fy);
            for &(px, py) in points.iter().skip(1) {
                if px < min_x { min_x = px; }
                if px > max_x { max_x = px; }
                if py < min_y { min_y = py; }
                if py > max_y { max_y = py; }
            }
            let pad = (width + 16.0).ceil() as i32;
            Some(RECT::new(
                min_x.floor() as i32 - pad,
                min_y.floor() as i32 - pad,
                max_x.ceil() as i32 + pad,
                max_y.ceil() as i32 + pad,
            ))
        }
        Annotation::Line { start, end, width, .. }
        | Annotation::Arrow { start, end, width, .. }
        | Annotation::Rect { start, end, width, .. } => {
            let pad = (width + 26.0).ceil() as i32; // arrowhead + glow + settle pulse
            Some(RECT::new(
                start.0.min(end.0).floor() as i32 - pad,
                start.1.min(end.1).floor() as i32 - pad,
                start.0.max(end.0).ceil() as i32 + pad,
                start.1.max(end.1).ceil() as i32 + pad,
            ))
        }
        Annotation::Text { pos, text, size, .. } => {
            let chars = text.chars().count().max(1) as f32;
            let est_w = (chars * size * 0.72 + 24.0).ceil() as i32;
            let est_h = (size * 1.8 + 16.0).ceil() as i32;
            let x = pos.0.floor() as i32;
            let y = pos.1.floor() as i32;
            Some(RECT::new(x - 12, y - 12, x + est_w + 12, y + est_h + 12))
        }
    }
}

fn ui_bounds(st: &OverlayState) -> Option<RECT> {
    let sel = st.sel?.normalized();
    let mut b = inflate_rect(sel, 42);
    // Leave generous room for top badge
    b.top -= 34;
    for btn in &st.buttons {
        b = union_rect(b, inflate_rect(btn.rect, 12));
    }
    if st.color_picker_open || st.color_picker_anim > 0.01 {
        if let Some((cp_rect, _)) = color_picker_rects(st) {
            b = union_rect(b, inflate_rect(cp_rect, 10));
        }
    }
    for ann in &st.annotations {
        if let Some(ab) = annotation_bounds(ann) {
            b = union_rect(b, ab);
        }
    }
    if let Some(ref ann) = st.active_ann {
        if let Some(ab) = annotation_bounds(ann) {
            b = union_rect(b, ab);
        }
    }
    Some(clamp_rect(b, st.capture.width, st.capture.height))
}

fn active_monitor_bounds(st: &OverlayState, r: RECT) -> RECT {
    let screen_pt = POINT {
        x: st.capture.vx + (r.left + r.right) / 2,
        y: st.capture.vy + r.bottom,
    };
    unsafe {
        let hmon = MonitorFromPoint(screen_pt, MONITOR_DEFAULTTONEAREST);
        if hmon != 0 {
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT::default(),
                rcWork: RECT::default(),
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                return RECT::new(
                    mi.rcMonitor.left - st.capture.vx,
                    mi.rcMonitor.top - st.capture.vy,
                    mi.rcMonitor.right - st.capture.vx,
                    mi.rcMonitor.bottom - st.capture.vy,
                );
            }
        }
    }
    RECT::new(0, 0, st.capture.width, st.capture.height)
}

fn action_bar_rect(r: RECT, mon: RECT) -> RECT {
    let gap = 2;
    let pad = 4;
    let act_bs = 30;
    let act_w = pad * 2 + 3 * act_bs + 2 * gap;
    let act_h = act_bs + pad * 2;
    let mut act_x = (r.right - act_w).max(mon.left + 4);
    if act_x + act_w > mon.right - 4 {
        act_x = (mon.right - act_w - 4).max(mon.left + 4);
    }
    let mut act_y = r.bottom + 6;
    if act_y + act_h > mon.bottom - 4 {
        act_y = (r.top - act_h - 6).max(mon.top + 4);
    }
    RECT::new(act_x, act_y, act_x + act_w, act_y + act_h)
}

fn color_picker_rects(st: &OverlayState) -> Option<(RECT, Vec<RECT>)> {
    let r = st.sel?.normalized();
    let mon = active_monitor_bounds(st, r);
    let act = action_bar_rect(r, mon);
    let count = PALETTE.len() as i32;
    let swatch = 22;
    let gap = 6;
    let pad = 8;
    let w = pad * 2 + count * swatch + (count - 1) * gap;
    let h = pad * 2 + swatch;

    let mut x = (r.right - w).max(mon.left + 4);
    if x + w > mon.right - 4 {
        x = (mon.right - w - 4).max(mon.left + 4);
    }
    let mut y = act.bottom + 6;
    if y + h > mon.bottom - 4 {
        y = (act.top - h - 6).max(mon.top + 4);
    }

    let mut swatches = Vec::with_capacity(PALETTE.len());
    for i in 0..PALETTE.len() {
        let sx = x + pad + (i as i32) * (swatch + gap);
        let sy = y + pad;
        swatches.push(RECT::new(sx, sy, sx + swatch, sy + swatch));
    }
    Some((RECT::new(x, y, x + w, y + h), swatches))
}

fn queue_dirty_full(st: &mut OverlayState) {
    let full = RECT::new(0, 0, st.capture.width, st.capture.height);
    st.dirty_rect = Some(full);
    st.dirty_pending = true;
}

fn queue_dirty_ui(st: &mut OverlayState) {
    compute_layout(st);
    let next = ui_bounds(st);
    let rect = match (st.prev_ui_rect, next) {
        (Some(a), Some(b)) => union_rect(a, b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => return,
    };
    let clamped = clamp_rect(rect, st.capture.width, st.capture.height);
    st.dirty_rect = Some(match st.dirty_rect {
        Some(prev) => union_rect(prev, clamped),
        None => clamped,
    });
    st.dirty_pending = true;
}

fn loword_i32(lp: LPARAM) -> i32 {
    (lp & 0xFFFF) as u16 as i16 as i32
}
fn hiword_i32(lp: LPARAM) -> i32 {
    ((lp >> 16) & 0xFFFF) as u16 as i16 as i32
}

fn current_color(st: &OverlayState) -> u32 {
    st.custom_color
}

fn compute_layout(st: &mut OverlayState) {
    st.buttons.clear();
    let Some(sel_raw) = st.sel else { return };
    let r = sel_raw.normalized();
    if r.width() < 4 || r.height() < 4 {
        return;
    }

    let mon = active_monitor_bounds(st, r);
    let bs = 28; // compact Lightshot-style icon button
    let gap = 2;
    let pad = 4;

    // Horizontal action bar below selection, right-aligned (Lightshot style: Copy, Save, Close)
    let act_items = [ButtonKind::Copy, ButtonKind::Save, ButtonKind::Close];
    let act_bs = 30;
    let act = action_bar_rect(r, mon);
    for (i, kind) in act_items.iter().enumerate() {
        let bx = act.left + pad + (i as i32) * (act_bs + gap);
        let by = act.top + pad;
        st.buttons.push(ToolbarButton {
            rect: RECT::new(bx, by, bx + act_bs, by + act_bs),
            kind: *kind,
        });
    }

    // Vertical edit bar on the right of selection, bottom-aligned to selection bottom (Lightshot style)
    let edit_items = [
        ButtonKind::Tool(Tool::Pen),
        ButtonKind::Tool(Tool::Line),
        ButtonKind::Tool(Tool::Arrow),
        ButtonKind::Tool(Tool::Rect),
        ButtonKind::Tool(Tool::Marker),
        ButtonKind::Tool(Tool::Text),
        ButtonKind::Color,
        ButtonKind::Undo,
    ];
    let edit_w = bs + pad * 2;
    let edit_h = pad * 2 + (edit_items.len() as i32) * bs + ((edit_items.len() as i32) - 1) * gap;
    let mut edit_x = r.right + 6;
    if edit_x + edit_w > mon.right - 4 {
        edit_x = (r.left - edit_w - 6).max(mon.left + 4);
    }
    let mut edit_y = r.bottom - edit_h;
    if edit_y < mon.top + 4 {
        edit_y = r.top.max(mon.top + 4);
    }
    if edit_y + edit_h > mon.bottom - 4 {
        edit_y = (mon.bottom - edit_h - 4).max(mon.top + 4);
    }
    for (i, kind) in edit_items.iter().enumerate() {
        let bx = edit_x + pad;
        let by = edit_y + pad + (i as i32) * (bs + gap);
        st.buttons.push(ToolbarButton {
            rect: RECT::new(bx, by, bx + bs, by + bs),
            kind: *kind,
        });
    }
}

fn hit_test_resize(r: RECT, x: i32, y: i32) -> DragMode {
    let t = 7;
    let on_l = (x - r.left).abs() <= t && y >= r.top - t && y <= r.bottom + t;
    let on_r = (x - r.right).abs() <= t && y >= r.top - t && y <= r.bottom + t;
    let on_t = (y - r.top).abs() <= t && x >= r.left - t && x <= r.right + t;
    let on_b = (y - r.bottom).abs() <= t && x >= r.left - t && x <= r.right + t;

    match (on_l, on_r, on_t, on_b) {
        (true, _, true, _) => DragMode::ResizeNW,
        (_, true, true, _) => DragMode::ResizeNE,
        (true, _, _, true) => DragMode::ResizeSW,
        (_, true, _, true) => DragMode::ResizeSE,
        (true, _, _, _) => DragMode::ResizeW,
        (_, true, _, _) => DragMode::ResizeE,
        (_, _, true, _) => DragMode::ResizeN,
        (_, _, _, true) => DragMode::ResizeS,
        _ => DragMode::None,
    }
}

fn cursor_for_mode(mode: DragMode) -> *const u16 {
    match mode {
        DragMode::ResizeNW | DragMode::ResizeSE => IDC_SIZENWSE,
        DragMode::ResizeNE | DragMode::ResizeSW => IDC_SIZENESW,
        DragMode::ResizeE | DragMode::ResizeW => IDC_SIZEWE,
        DragMode::ResizeN | DragMode::ResizeS => IDC_SIZENS,
        DragMode::Moving => IDC_SIZEALL,
        _ => IDC_CROSS,
    }
}

/// Commits and destroys the inline EDIT control while holding NO RefCell borrow
/// during DestroyWindow / SetFocus / InvalidateRect.
unsafe fn commit_text_edit_standalone() {
    let info = STATE.with(|s| {
        let mut borrow = s.try_borrow_mut().ok()?;
        let st = borrow.as_mut()?;
        if st.text_edit == 0 {
            return None;
        }
        let edit = st.text_edit;
        let hwnd = st.hwnd;
        let pos = st.text_pos;
        let color = current_color(st);
        st.text_edit = 0;
        Some((edit, hwnd, pos, color))
    });
    let Some((edit, hwnd, pos, color)) = info else { return };

    let len = GetWindowTextLengthW(edit);
    let text = if len > 0 {
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(edit, buf.as_mut_ptr(), len + 1);
        if copied > 0 {
            Some(String::from_utf16_lossy(&buf[..copied as usize]).trim().to_string())
        } else {
            None
        }
    } else {
        None
    };

    DestroyWindow(edit);
    let dirty = STATE.with(|s| {
        let Ok(mut borrow) = s.try_borrow_mut() else { return None };
        let st = borrow.as_mut()?;
        if let Some(t) = text.filter(|t| !t.is_empty()) {
            st.annotations.push(Annotation::Text {
                pos,
                text: t,
                color,
                size: 20.0,
            });
            st.ann_anim.push(0.0);
        }
        queue_dirty_ui(st);
        st.dirty_pending = false;
        st.dirty_rect.take()
    });
    SetFocus(hwnd);
    if let Some(r) = dirty {
        InvalidateRect(hwnd, &r, 0);
        UpdateWindow(hwnd);
    } else {
        InvalidateRect(hwnd, ptr::null(), 0);
    }
}

/// Spawns the inline EDIT control while holding NO RefCell borrow during
/// CreateWindowExW / SendMessageW / SetFocus.
unsafe fn spawn_text_edit_standalone(x: i32, y: i32) {
    commit_text_edit_standalone();
    let target = STATE.with(|s| {
        let mut borrow = s.try_borrow_mut().ok()?;
        let st = borrow.as_mut()?;
        st.text_pos = (x as f32, y as f32);
        Some((st.hwnd, st.text_font))
    });
    let Some((hwnd, text_font)) = target else { return };

    let cls = wide("EDIT");
    let empty = wide("");
    let edit = CreateWindowExW(
        0,
        cls.as_ptr(),
        empty.as_ptr(),
        WS_CHILD | WS_VISIBLE | WS_BORDER | ES_LEFT | ES_AUTOHSCROLL | ES_WANTRETURN,
        x,
        y,
        220,
        30,
        hwnd,
        ID_TEXT_EDIT,
        GetModuleHandleW(ptr::null()),
        ptr::null_mut(),
    );
    if edit != 0 {
        STATE.with(|s| {
            if let Ok(mut borrow) = s.try_borrow_mut() {
                if let Some(st) = borrow.as_mut() {
                    st.text_edit = edit;
                }
            }
        });
        if text_font != 0 {
            SendMessageW(edit, WM_SETFONT, text_font as WPARAM, 1);
        }
        SetFocus(edit);
    }
}

unsafe fn do_copy() {
    commit_text_edit_standalone();
    let payload = STATE.with(|s| {
        let mut borrow = s.try_borrow_mut().ok()?;
        let st = borrow.as_mut()?;
        let r = st.sel?.normalized();
        if r.width() < 2 || r.height() < 2 {
            return None;
        }
        let composed = st.capture.compose_region(r, &st.annotations);
        Some((st.owner_hwnd, st.on_notify, st.on_selection_saved, r, composed))
    });

    let Some((owner, notify, on_sel_saved, sel_rect, composed)) = payload else { return };
    let (bgra, w, h) = match composed {
        Ok(v) => v,
        Err(e) => {
            notify("Cishoot error".into(), e, NIIF_ERROR);
            return;
        }
    };

    match copy_bgra_reliable(owner, &bgra, w, h) {
        Ok(rep) => {
            let fmt = match (rep.wrote_dib, rep.wrote_png) {
                (true, true) => "DIB+PNG",
                (true, false) => "DIB",
                _ => "PNG",
            };
            let msg = if rep.attempts > 1 {
                format!("Copied {}x{} ({}, retry #{})", w, h, fmt, rep.attempts)
            } else {
                format!("Copied {}x{} ({})", w, h, fmt)
            };
            on_sel_saved(sel_rect);
            close_overlay();
            notify("Cishoot".into(), msg, NIIF_INFO);
        }
        Err(e) => {
            notify("Cishoot copy failed".into(), e, NIIF_ERROR);
        }
    }
}

unsafe fn do_save() {
    commit_text_edit_standalone();
    let payload = STATE.with(|s| {
        let mut borrow = s.try_borrow_mut().ok()?;
        let st = borrow.as_mut()?;
        let r = st.sel?.normalized();
        if r.width() < 2 || r.height() < 2 {
            return None;
        }
        let composed = st.capture.compose_region(r, &st.annotations);
        Some((st.hwnd, st.on_notify, st.on_selection_saved, st.save_format, st.save_dir.clone(), r, composed))
    });

    let Some((hwnd, notify, on_sel_saved, save_format, save_dir, sel_rect, composed)) = payload else { return };
    let (bgra, w, h) = match composed {
        Ok(v) => v,
        Err(e) => {
            notify("Cishoot error".into(), e, NIIF_ERROR);
            return;
        }
    };

    let _ = hwnd;
    let dir = if save_dir.is_empty() {
        crate::config::default_save_dir()
    } else {
        save_dir
    };
    if !dir.is_empty() {
        let _ = std::fs::create_dir_all(&dir);
    }
    let filename = crate::config::next_screenshot_name(&dir, save_format.ext());
    let full_path = if dir.is_empty() {
        std::path::PathBuf::from(&filename)
    } else {
        std::path::PathBuf::from(&dir).join(&filename)
    };
    let path_str = full_path.to_string_lossy().to_string();

    // Direct save at highest quality (100 for JPEG; lossless for PNG/BMP) without confirmation dialog
    match save_bgra_to_file_with_quality(&bgra, w, h, &path_str, 100) {
        Ok(()) => {
            on_sel_saved(sel_rect);
            close_overlay();
            notify("Cishoot saved".into(), path_str, NIIF_INFO);
        }
        Err(e) => {
            notify("Cishoot save failed".into(), e, NIIF_ERROR);
        }
    }
}

unsafe fn round_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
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

unsafe fn fill_round(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
    let p = round_rect_path(x, y, w, h, r);
    if p.is_null() { return; }
    let mut br: *mut GpBrush = ptr::null_mut();
    if GdipCreateSolidFill(color, &mut br) == 0 && !br.is_null() {
        GdipFillPath(g, br, p);
        GdipDeleteBrush(br);
    }
    GdipDeletePath(p);
}

unsafe fn stroke_round(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, width: f32) {
    let p = round_rect_path(x, y, w, h, r);
    if p.is_null() { return; }
    let mut pen: *mut GpPen = ptr::null_mut();
    if GdipCreatePen1(color, width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
        GdipDrawPath(g, pen, p);
        GdipDeletePen(pen);
    }
    GdipDeletePath(p);
}

unsafe fn draw_overlay(st: &mut OverlayState, hdc: HDC, paint_rc: RECT) {
    let vw = st.capture.width;
    let vh = st.capture.height;
    let clip = clamp_rect(paint_rc, vw, vh);
    let cw = clip.width();
    let ch = clip.height();
    if cw <= 0 || ch <= 0 {
        return;
    }
    let dc = st.bb_dc;
    let src_dc = st.src_dc;

    // 1. Copy only dirty region of dimmed desktop
    SelectObject(src_dc, st.capture.hbmp_dim);
    BitBlt(dc, clip.left, clip.top, cw, ch, src_dc, clip.left, clip.top, SRCCOPY);

    // 2. If selection intersects dirty region, punch out crisp un-dimmed pixels
    if let Some(sel_raw) = st.sel {
        let r = sel_raw.normalized();
        let il = r.left.max(clip.left);
        let it = r.top.max(clip.top);
        let ir = r.right.min(clip.right);
        let ib = r.bottom.min(clip.bottom);
        if ir > il && ib > it {
            SelectObject(src_dc, st.capture.hbmp_full);
            BitBlt(dc, il, it, ir - il, ib - it, src_dc, il, it, SRCCOPY);
        }
    }

    // 3. Recompute toolbar layout and save bounds for next dirty-rect pass
    compute_layout(st);
    st.prev_ui_rect = ui_bounds(st);

    // 4. GDI+ layer clipped to dirty region
    let mut g: *mut GpGraphics = ptr::null_mut();
    if GdipCreateFromHDC(dc, &mut g) == 0 && !g.is_null() {
        GdipSetClipRectI(g, clip.left, clip.top, cw, ch, COMBINE_MODE_REPLACE);
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetTextRenderingHint(g, TextRenderingHintClearTypeGridFit);

        // Existing annotations (with smooth pop-in halo animation on newly committed items)
        render_annotations(g, &st.annotations, 0.0, 0.0);
        for (i, ann) in st.annotations.iter().enumerate() {
            let p = st.ann_anim.get(i).copied().unwrap_or(1.0);
            if p < 0.999 {
                draw_annotation_pulse(g, ann, p);
            }
        }
        if let Some(ref active) = st.active_ann {
            draw_annotation_preview_glow(g, active);
            render_annotations(g, std::slice::from_ref(active), 0.0, 0.0);
        }

        if let Some(sel_raw) = st.sel {
            let r = sel_raw.normalized();
            if r.width() > 1 && r.height() > 1 {
                // Lightshot-style dashed black + white marching border (smooth 60fps dash offset)
                let mut pen_blk: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(0xFF00_0000, 1.0, UnitPixel, &mut pen_blk) == 0 && !pen_blk.is_null() {
                    GdipDrawRectangle(g, pen_blk, r.left as f32, r.top as f32, r.width() as f32, r.height() as f32);
                    GdipDeletePen(pen_blk);
                }
                let mut pen_wht: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(0xFFFF_FFFF, 1.0, UnitPixel, &mut pen_wht) == 0 && !pen_wht.is_null() {
                    GdipSetPenDashStyle(pen_wht, DASH_STYLE_DASH);
                    GdipSetPenDashOffset(pen_wht, st.dash_offset);
                    GdipDrawRectangle(g, pen_wht, r.left as f32, r.top as f32, r.width() as f32, r.height() as f32);
                    GdipDeletePen(pen_wht);
                }

                // 8 small white square resize handles with black borders (Lightshot style)
                let pts = [
                    (r.left, r.top), ((r.left + r.right) / 2, r.top), (r.right, r.top),
                    (r.right, (r.top + r.bottom) / 2), (r.right, r.bottom),
                    ((r.left + r.right) / 2, r.bottom), (r.left, r.bottom),
                    (r.left, (r.top + r.bottom) / 2),
                ];
                let mut hbrush: *mut GpBrush = ptr::null_mut();
                let mut hpen: *mut GpPen = ptr::null_mut();
                let _ = GdipCreateSolidFill(0xFFFF_FFFF, &mut hbrush);
                let _ = GdipCreatePen1(0xFF00_0000, 1.0, UnitPixel, &mut hpen);
                for (hx, hy) in pts {
                    if !hbrush.is_null() {
                        GdipFillRectangle(g, hbrush, (hx - 3) as f32, (hy - 3) as f32, 6.0, 6.0);
                    }
                    if !hpen.is_null() {
                        GdipDrawRectangle(g, hpen, (hx - 3) as f32, (hy - 3) as f32, 6.0, 6.0);
                    }
                }
                if !hbrush.is_null() { GdipDeleteBrush(hbrush); }
                if !hpen.is_null() { GdipDeletePen(hpen); }

                // Dimension pill above top-left corner (Lightshot style: "446x310")
                let badge = format!("{}x{}", r.width(), r.height());
                let badge_w = ((badge.len() as f32) * 7.5 + 16.0).max(58.0);
                let badge_h = 20.0f32;
                let bx = (r.left as f32).clamp(4.0, (vw as f32) - badge_w - 4.0);
                let mut by = (r.top as f32) - badge_h - 6.0;
                if by < 4.0 {
                    by = (r.top as f32) + 6.0;
                }
                let pill_a = ((0.90 * st.ui_reveal.max(0.55)) * 255.0).round().clamp(0.0, 255.0) as u32;
                fill_round(g, bx, by, badge_w, badge_h, 4.0, (pill_a << 24) | 0x00_141414);
                draw_pill_cached(g, st, bx, by, badge_w, badge_h, &badge, 0xFF_FFFFFF);
            }
        }

        // Draw Lightshot-style toolbars with smooth reveal & hover animations
        draw_toolbars(g, st);

        GdipResetClip(g);
        GdipDeleteGraphics(g);
    }

    // Blit ONLY dirty rectangle to window DC (60fps even on 3 monitors!)
    BitBlt(hdc, clip.left, clip.top, cw, ch, dc, clip.left, clip.top, SRCCOPY);
    st.last_paint = Instant::now();
}

unsafe fn draw_pill_cached(
    g: *mut GpGraphics,
    st: &OverlayState,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    fg: u32,
) {
    if st.pill_font.is_null() {
        return;
    }
    let mut fbr: *mut GpBrush = ptr::null_mut();
    if GdipCreateSolidFill(fg, &mut fbr) == 0 && !fbr.is_null() {
        let wl: Vec<u16> = label.encode_utf16().collect();
        let rc = RectF { x, y, width: w, height: h };
        GdipDrawString(g, wl.as_ptr(), wl.len() as i32, st.pill_font, &rc, st.pill_fmt, fbr);
        GdipDeleteBrush(fbr);
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

fn with_alpha(color: u32, a: f32) -> u32 {
    let alpha = (a.clamp(0.0, 1.0) * 255.0).round() as u32;
    (alpha << 24) | (color & 0x00FF_FFFF)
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

/// Subtle live glow while actively dragging an Arrow, Line, or Rect for crisp visual feedback.
unsafe fn draw_annotation_preview_glow(g: *mut GpGraphics, ann: &Annotation) {
    match ann {
        Annotation::Arrow { start, end, color, width } => {
            let mut pen: *mut GpPen = ptr::null_mut();
            let glow = with_alpha(*color, 0.28);
            if GdipCreatePen1(glow, *width + 5.0, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipSetPenStartCap(pen, LineCapRound);
                let mut cap: *mut GpAdjustableArrowCap = ptr::null_mut();
                let cap_size = (*width * 2.1).max(6.5);
                if GdipCreateAdjustableArrowCap(cap_size, cap_size * 0.80, 1, &mut cap) == 0 && !cap.is_null() {
                    GdipSetPenCustomEndCap(pen, cap);
                    GdipDeleteCustomLineCap(cap);
                }
                GdipDrawLine(g, pen, start.0, start.1, end.0, end.1);
                GdipDeletePen(pen);
            }
        }
        Annotation::Line { start, end, color, width } => {
            let mut pen: *mut GpPen = ptr::null_mut();
            let glow = with_alpha(*color, 0.25);
            if GdipCreatePen1(glow, *width + 4.5, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
                GdipDrawLine(g, pen, start.0, start.1, end.0, end.1);
                GdipDeletePen(pen);
            }
        }
        Annotation::Rect { start, end, color, width } => {
            let x = start.0.min(end.0);
            let y = start.1.min(end.1);
            let w = (end.0 - start.0).abs();
            let h = (end.1 - start.1).abs();
            if w > 0.5 && h > 0.5 {
                let mut pen: *mut GpPen = ptr::null_mut();
                let glow = with_alpha(*color, 0.24);
                if GdipCreatePen1(glow, *width + 4.0, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                    GdipSetPenLineJoin(pen, LineJoinRound);
                    GdipDrawRectangle(g, pen, x, y, w, h);
                    GdipDeletePen(pen);
                }
            }
        }
        _ => {}
    }
}

/// Smooth ease-out settle pulse played right after committing an annotation.
unsafe fn draw_annotation_pulse(g: *mut GpGraphics, ann: &Annotation, progress: f32) {
    let e = ease_out_cubic(progress);
    let fade = (1.0 - e) * 0.42;
    let expand = e * 7.0;
    if fade <= 0.01 {
        return;
    }
    match ann {
        Annotation::Arrow { start, end, color, width } => {
            let mut pen: *mut GpPen = ptr::null_mut();
            if GdipCreatePen1(with_alpha(*color, fade), *width + expand, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipSetPenStartCap(pen, LineCapRound);
                let mut cap: *mut GpAdjustableArrowCap = ptr::null_mut();
                let cap_size = (*width * 1.9 + expand * 0.4).max(6.0);
                if GdipCreateAdjustableArrowCap(cap_size, cap_size * 0.78, 1, &mut cap) == 0 && !cap.is_null() {
                    GdipSetPenCustomEndCap(pen, cap);
                    GdipDeleteCustomLineCap(cap);
                }
                GdipDrawLine(g, pen, start.0, start.1, end.0, end.1);
                GdipDeletePen(pen);
            }
        }
        Annotation::Line { start, end, color, width } => {
            let mut pen: *mut GpPen = ptr::null_mut();
            if GdipCreatePen1(with_alpha(*color, fade), *width + expand, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
                GdipDrawLine(g, pen, start.0, start.1, end.0, end.1);
                GdipDeletePen(pen);
            }
        }
        Annotation::Rect { start, end, color, width } => {
            let x = start.0.min(end.0) - expand * 0.5;
            let y = start.1.min(end.1) - expand * 0.5;
            let w = (end.0 - start.0).abs() + expand;
            let h = (end.1 - start.1).abs() + expand;
            let mut pen: *mut GpPen = ptr::null_mut();
            if GdipCreatePen1(with_alpha(*color, fade), *width + 1.5, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipSetPenLineJoin(pen, LineJoinRound);
                GdipDrawRectangle(g, pen, x, y, w, h);
                GdipDeletePen(pen);
            }
        }
        Annotation::Pen { points, color, width } | Annotation::Marker { points, color, width } => {
            if points.len() >= 2 {
                let mut pen: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(with_alpha(*color, fade * 0.65), *width + expand * 0.7, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                    GdipSetPenStartCap(pen, LineCapRound);
                    GdipSetPenEndCap(pen, LineCapRound);
                    GdipSetPenLineJoin(pen, LineJoinRound);
                    let pts: Vec<PointF> = points.iter().map(|(x, y)| PointF { x: *x, y: *y }).collect();
                    GdipDrawLines(g, pen, pts.as_ptr(), pts.len() as i32);
                    GdipDeletePen(pen);
                }
            }
        }
        Annotation::Text { pos, color, size, .. } => {
            let r = 8.0 + expand * 2.2;
            let mut pen: *mut GpPen = ptr::null_mut();
            if GdipCreatePen1(with_alpha(*color, fade), 2.0, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipDrawEllipse(g, pen, pos.0 - r * 0.5, pos.1 + size * 0.5 - r * 0.5, r, r);
                GdipDeletePen(pen);
            }
        }
    }
}

unsafe fn draw_icon(
    g: *mut GpGraphics,
    kind: ButtonKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
    sel_color: u32,
) {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let mut pen: *mut GpPen = ptr::null_mut();
    let _ = GdipCreatePen1(color, 1.7, UnitPixel, &mut pen);
    if !pen.is_null() {
        GdipSetPenStartCap(pen, LineCapRound);
        GdipSetPenEndCap(pen, LineCapRound);
        GdipSetPenLineJoin(pen, LineJoinRound);
    }

    match kind {
        ButtonKind::Tool(Tool::Pen) => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx - 5.5, cy + 5.5, cx + 4.5, cy - 4.5);
                GdipDrawLine(g, pen, cx - 2.5, cy + 6.5, cx + 6.5, cy - 2.5);
                GdipDrawLine(g, pen, cx + 4.5, cy - 4.5, cx + 6.5, cy - 2.5);
                GdipDrawLine(g, pen, cx - 5.5, cy + 5.5, cx - 6.5, cy + 7.0);
                GdipDrawLine(g, pen, cx - 6.5, cy + 7.0, cx - 2.5, cy + 6.5);
            }
        }
        ButtonKind::Tool(Tool::Line) => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx - 6.0, cy + 6.0, cx + 6.0, cy - 6.0);
            }
        }
        ButtonKind::Tool(Tool::Arrow) => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx - 6.0, cy + 6.0, cx + 5.5, cy - 5.5);
                GdipDrawLine(g, pen, cx + 0.5, cy - 5.5, cx + 5.5, cy - 5.5);
                GdipDrawLine(g, pen, cx + 5.5, cy - 5.5, cx + 5.5, cy - 0.5);
            }
        }
        ButtonKind::Tool(Tool::Rect) => {
            if !pen.is_null() {
                GdipDrawRectangle(g, pen, cx - 6.0, cy - 5.0, 12.0, 10.0);
            }
        }
        ButtonKind::Tool(Tool::Marker) => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx - 3.5, cy + 4.0, cx + 3.5, cy - 6.0);
                GdipDrawLine(g, pen, cx + 1.0, cy + 5.5, cx + 7.0, cy - 3.0);
                GdipDrawLine(g, pen, cx + 3.5, cy - 6.0, cx + 7.0, cy - 3.0);
                GdipDrawLine(g, pen, cx - 3.5, cy + 4.0, cx + 1.0, cy + 5.5);
                GdipDrawLine(g, pen, cx - 7.0, cy + 6.5, cx + 0.0, cy + 6.5);
            }
        }
        ButtonKind::Tool(Tool::Text) => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx - 5.5, cy - 5.5, cx + 5.5, cy - 5.5);
                GdipDrawLine(g, pen, cx - 5.5, cy - 5.5, cx - 5.5, cy - 3.5);
                GdipDrawLine(g, pen, cx + 5.5, cy - 5.5, cx + 5.5, cy - 3.5);
                GdipDrawLine(g, pen, cx, cy - 5.5, cx, cy + 6.0);
                GdipDrawLine(g, pen, cx - 2.5, cy + 6.0, cx + 2.5, cy + 6.0);
            }
        }
        ButtonKind::Color => {
            let sw = 16.0;
            let sx = cx - sw * 0.5;
            let sy = cy - sw * 0.5;
            let mut cbr: *mut GpBrush = ptr::null_mut();
            if GdipCreateSolidFill(sel_color, &mut cbr) == 0 && !cbr.is_null() {
                GdipFillRectangle(g, cbr, sx, sy, sw, sw);
                GdipDeleteBrush(cbr);
            }
            let mut cpen: *mut GpPen = ptr::null_mut();
            if GdipCreatePen1(0xFF_333333, 1.0, UnitPixel, &mut cpen) == 0 && !cpen.is_null() {
                GdipDrawRectangle(g, cpen, sx, sy, sw, sw);
                GdipDeletePen(cpen);
            }
        }
        ButtonKind::Undo => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx + 5.0, cy + 4.0, cx + 5.0, cy - 1.0);
                GdipDrawLine(g, pen, cx + 5.0, cy - 1.0, cx - 4.5, cy - 1.0);
                GdipDrawLine(g, pen, cx - 4.5, cy - 1.0, cx - 1.0, cy - 4.5);
                GdipDrawLine(g, pen, cx - 4.5, cy - 1.0, cx - 1.0, cy + 2.5);
            }
        }
        ButtonKind::Copy => {
            if !pen.is_null() {
                GdipDrawRectangle(g, pen, cx - 5.5, cy - 6.5, 9.0, 11.0);
                GdipDrawRectangle(g, pen, cx - 2.5, cy - 3.5, 9.0, 11.0);
            }
        }
        ButtonKind::Save => {
            if !pen.is_null() {
                GdipDrawRectangle(g, pen, cx - 6.0, cy - 6.0, 12.0, 12.0);
                GdipDrawRectangle(g, pen, cx - 3.5, cy - 6.0, 7.0, 4.0);
                GdipDrawRectangle(g, pen, cx - 3.5, cy + 1.0, 7.0, 5.0);
            }
        }
        ButtonKind::Close => {
            if !pen.is_null() {
                GdipDrawLine(g, pen, cx - 5.0, cy - 5.0, cx + 5.0, cy + 5.0);
                GdipDrawLine(g, pen, cx + 5.0, cy - 5.0, cx - 5.0, cy + 5.0);
            }
        }
        ButtonKind::Tool(Tool::Select) => {}
    }
    if !pen.is_null() {
        GdipDeletePen(pen);
    }
}

unsafe fn draw_toolbars(g: *mut GpGraphics, st: &OverlayState) {
    if st.buttons.is_empty() {
        return;
    }

    let reveal = ease_out_cubic(st.ui_reveal);
    let slide_y = (1.0 - reveal) * 5.0;
    let panel_bg = with_alpha(0x00_F2F2F2, 0.96 * reveal.max(0.15));
    let panel_shadow = with_alpha(0x00_000000, 0.20 * reveal);
    let panel_border = with_alpha(0x00_A8A8A8, reveal.max(0.25));

    // Lightshot-style soft light-gray rounded toolbar panels (first 3 = action bar, rest = edit bar)
    let groups: [&[ToolbarButton]; 2] = if st.buttons.len() >= 3 {
        [&st.buttons[..3], &st.buttons[3..]]
    } else {
        [&st.buttons[..], &[]]
    };
    for grp in groups {
        if grp.is_empty() {
            continue;
        }
        let left = (grp.iter().map(|b| b.rect.left).min().unwrap() - 4) as f32;
        let top = (grp.iter().map(|b| b.rect.top).min().unwrap() - 4) as f32 + slide_y;
        let right = (grp.iter().map(|b| b.rect.right).max().unwrap() + 4) as f32;
        let bottom = (grp.iter().map(|b| b.rect.bottom).max().unwrap() + 4) as f32 + slide_y;
        fill_round(g, left + 1.0, top + 1.5, right - left, bottom - top, 5.0, panel_shadow);
        fill_round(g, left, top, right - left, bottom - top, 5.0, panel_bg);
        stroke_round(g, left, top, right - left, bottom - top, 5.0, panel_border, 1.0);
    }

    let sel_color = with_alpha(current_color(st), reveal.max(0.2));
    for (idx, btn) in st.buttons.iter().enumerate() {
        let h_amt = st.hover_anim.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        let active = match btn.kind {
            ButtonKind::Tool(t) => st.tool == t,
            _ => false,
        };
        let x = btn.rect.left as f32;
        let y = btn.rect.top as f32 + slide_y;
        let w = btn.rect.width() as f32;
        let h = btn.rect.height() as f32;

        if active {
            fill_round(g, x + 1.0, y + 1.0, w - 2.0, h - 2.0, 3.0, with_alpha(0x00_D0E4F7, reveal));
            stroke_round(g, x + 1.0, y + 1.0, w - 2.0, h - 2.0, 3.0, with_alpha(0x00_3B82F6, reveal), 1.0);
        } else if h_amt > 0.01 {
            let hbase = if btn.kind == ButtonKind::Close { 0x00_FEE2E2 } else { 0x00_DCDCDC };
            fill_round(g, x + 1.0, y + 1.0, w - 2.0, h - 2.0, 3.0, with_alpha(hbase, h_amt * reveal));
        }

        let base_icon = if active {
            0xFF_1D4ED8
        } else if btn.kind == ButtonKind::Close {
            lerp_color(0xFF_3A3A3A, 0xFF_DC2626, h_amt)
        } else {
            0xFF_3A3A3A
        };
        let icon_col = with_alpha(base_icon, reveal.max(0.2));
        draw_icon(g, btn.kind, x, y, w, h, icon_col, sel_color);
    }

    // Inline simple color picker popover below the screenshot selection box
    if st.color_picker_anim > 0.01 {
        if let Some((cp_rect, swatches)) = color_picker_rects(st) {
            let ca = ease_out_cubic(st.color_picker_anim);
            let slide = (1.0 - ca) * 6.0;
            let px = cp_rect.left as f32;
            let py = cp_rect.top as f32 + slide;
            let pw = cp_rect.width() as f32;
            let ph = cp_rect.height() as f32;

            fill_round(g, px + 1.0, py + 2.0, pw, ph, 7.0, with_alpha(0x00_000000, 0.22 * ca));
            fill_round(g, px, py, pw, ph, 7.0, with_alpha(0x00_F8FAFC, 0.98 * ca));
            stroke_round(g, px, py, pw, ph, 7.0, with_alpha(0x00_CBD5E1, ca), 1.0);

            for (i, sw) in swatches.iter().enumerate() {
                let col = with_alpha(PALETTE[i], ca);
                let sx = sw.left as f32;
                let sy = sw.top as f32 + slide;
                let ss = sw.width() as f32;
                let is_sel = st.custom_color == PALETTE[i];
                let is_hov = st.color_hover == Some(i);

                fill_round(g, sx, sy, ss, ss, 5.0, col);
                if is_sel {
                    stroke_round(g, sx - 2.0, sy - 2.0, ss + 4.0, ss + 4.0, 6.0, with_alpha(0x00_2563EB, ca), 2.0);
                } else if is_hov {
                    stroke_round(g, sx - 1.5, sy - 1.5, ss + 3.0, ss + 3.0, 6.0, with_alpha(0x00_64748B, ca), 1.5);
                } else if PALETTE[i] == 0xFFFF_FFFF {
                    stroke_round(g, sx, sy, ss, ss, 5.0, with_alpha(0x00_CBD5E1, ca), 1.0);
                }
            }
        }
    }
}

unsafe fn handle_button_click(kind: ButtonKind) {
    match kind {
        ButtonKind::Tool(t) => {
            commit_text_edit_standalone();
            let dirty = STATE.with(|s| {
                let Ok(mut borrow) = s.try_borrow_mut() else { return None };
                let st = borrow.as_mut()?;
                st.tool = if st.tool == t { Tool::Select } else { t };
                queue_dirty_ui(st);
                st.dirty_pending = false;
                st.dirty_rect.take().map(|r| (st.hwnd, r))
            });
            if let Some((h, r)) = dirty {
                InvalidateRect(h, &r, 0);
                UpdateWindow(h);
            }
        }
        ButtonKind::Color => {
            let dirty = STATE.with(|s| {
                let Ok(mut borrow) = s.try_borrow_mut() else { return None };
                let st = borrow.as_mut()?;
                st.color_picker_open = !st.color_picker_open;
                st.color_hover = None;
                queue_dirty_ui(st);
                st.dirty_pending = false;
                st.dirty_rect.take().map(|r| (st.hwnd, r))
            });
            if let Some((h, r)) = dirty {
                InvalidateRect(h, &r, 0);
                UpdateWindow(h);
            }
        }
        ButtonKind::Undo => {
            let dirty = STATE.with(|s| {
                let Ok(mut borrow) = s.try_borrow_mut() else { return None };
                let st = borrow.as_mut()?;
                st.annotations.pop();
                st.ann_anim.pop();
                queue_dirty_ui(st);
                st.dirty_pending = false;
                st.dirty_rect.take().map(|r| (st.hwnd, r))
            });
            if let Some((h, r)) = dirty {
                InvalidateRect(h, &r, 0);
                UpdateWindow(h);
            }
        }
        ButtonKind::Copy => do_copy(),
        ButtonKind::Save => do_save(),
        ButtonKind::Close => close_overlay(),
    }
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if !is_overlay_open() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
            let hdc = BeginPaint(hwnd, &mut ps);
            STATE.with(|s| {
                if let Ok(mut borrow) = s.try_borrow_mut() {
                    if let Some(st) = borrow.as_mut() {
                        draw_overlay(st, hdc, ps.rcPaint);
                    }
                }
            });
            EndPaint(hwnd, &ps);
            0
        }
        WM_TIMER => {
            if wparam == TIMER_FRAME {
                let dirty = STATE.with(|s| {
                    let Ok(mut borrow) = s.try_borrow_mut() else { return None };
                    let st = borrow.as_mut()?;

                    let now = Instant::now();
                    let dt = now.duration_since(st.last_frame).as_secs_f32().clamp(0.001, 0.05);
                    st.last_frame = now;

                    let mut anim_dirty = false;

                    // Marching ants border animation at smooth 60fps when selection exists
                    if st.sel.is_some() {
                        st.dash_offset = (st.dash_offset + dt * 16.0) % 12.0;
                        anim_dirty = true;
                    }

                    // Smooth toolbar reveal animation
                    let target_reveal = if st.sel.is_some() { 1.0 } else { 0.0 };
                    let r_diff = target_reveal - st.ui_reveal;
                    if r_diff.abs() > 0.005 {
                        st.ui_reveal = (st.ui_reveal + r_diff * (dt * 12.0).min(1.0)).clamp(0.0, 1.0);
                        anim_dirty = true;
                    } else {
                        st.ui_reveal = target_reveal;
                    }

                    // Smooth per-button hover fade
                    let btn_count = st.buttons.len().min(st.hover_anim.len());
                    for i in 0..btn_count {
                        let target = if st.hover_btn == Some(i) { 1.0 } else { 0.0 };
                        let diff = target - st.hover_anim[i];
                        if diff.abs() > 0.01 {
                            st.hover_anim[i] = (st.hover_anim[i] + diff * (dt * 16.0).min(1.0)).clamp(0.0, 1.0);
                            anim_dirty = true;
                        } else {
                            st.hover_anim[i] = target;
                        }
                    }

                    // Smooth pop-in pulse on newly committed annotations
                    for p in st.ann_anim.iter_mut() {
                        if *p < 1.0 {
                            *p = (*p + dt * 4.2).min(1.0);
                            anim_dirty = true;
                        }
                    }

                    // Smooth 60fps color picker popover reveal
                    let cp_target = if st.color_picker_open { 1.0 } else { 0.0 };
                    let cp_diff = cp_target - st.color_picker_anim;
                    if cp_diff.abs() > 0.005 {
                        st.color_picker_anim = (st.color_picker_anim + cp_diff * (dt * 16.0).min(1.0)).clamp(0.0, 1.0);
                        anim_dirty = true;
                    } else {
                        st.color_picker_anim = cp_target;
                    }

                    if anim_dirty && !st.dirty_pending {
                        queue_dirty_ui(st);
                    }

                    if st.dirty_pending {
                        st.dirty_pending = false;
                        st.dirty_rect.take()
                    } else {
                        None
                    }
                });
                if let Some(r) = dirty {
                    InvalidateRect(hwnd, &r, 0);
                }
            }
            0
        }
        WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            SetTextColor(hdc, rgb(255, 59, 48));
            SetBkColor(hdc, rgb(255, 255, 255));
            GetStockObject(0) // WHITE_BRUSH (no GDI leak)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let ctrl = (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0;
            if wparam == VK_ESCAPE {
                let edit_to_destroy = STATE.with(|s| {
                    let mut borrow = s.try_borrow_mut().ok()?;
                    let st = borrow.as_mut()?;
                    if st.text_edit != 0 {
                        let e = st.text_edit;
                        st.text_edit = 0;
                        return Some((e, st.hwnd));
                    }
                    None
                });
                if let Some((e, h)) = edit_to_destroy {
                    DestroyWindow(e);
                    SetFocus(h);
                } else {
                    close_overlay();
                }
                return 0;
            }
            if wparam == VK_RETURN {
                let has_edit = STATE.with(|s| {
                    s.try_borrow().ok().and_then(|b| b.as_ref().map(|st| st.text_edit != 0)).unwrap_or(false)
                });
                if has_edit {
                    commit_text_edit_standalone();
                } else {
                    do_copy();
                }
                return 0;
            }
            if ctrl && wparam == ('A' as usize) {
                let dirty_hwnd = STATE.with(|s| {
                    let Ok(mut borrow) = s.try_borrow_mut() else { return None };
                    let st = borrow.as_mut()?;
                    st.sel = Some(RECT::new(0, 0, st.capture.width, st.capture.height));
                    st.drag = DragMode::None;
                    st.color_picker_open = false;
                    st.ui_reveal = 1.0;
                    compute_layout(st);
                    queue_dirty_full(st);
                    st.dirty_pending = false;
                    st.dirty_rect.take();
                    Some(st.hwnd)
                });
                if let Some(h) = dirty_hwnd {
                    InvalidateRect(h, ptr::null(), 0);
                    UpdateWindow(h);
                }
                return 0;
            }
            if ctrl && wparam == VK_C {
                do_copy();
                return 0;
            }
            if ctrl && wparam == (VK_S as usize) {
                do_save();
                return 0;
            }
            if ctrl && wparam == VK_Z {
                let dirty = STATE.with(|s| {
                    let Ok(mut borrow) = s.try_borrow_mut() else { return None };
                    let st = borrow.as_mut()?;
                    st.annotations.pop();
                    st.ann_anim.pop();
                    queue_dirty_ui(st);
                    st.dirty_pending = false;
                    st.dirty_rect.take().map(|r| (st.hwnd, r))
                });
                if let Some((h, r)) = dirty {
                    InvalidateRect(h, &r, 0);
                    UpdateWindow(h);
                }
                return 0;
            }
            0
        }
        WM_SETCURSOR => {
            let handled = STATE.with(|s| {
                if let Ok(borrow) = s.try_borrow() {
                    if let Some(st) = borrow.as_ref() {
                        if st.hover_btn.is_some() {
                            SetCursor(LoadCursorW(0, IDC_HAND));
                            return true;
                        }
                        if st.tool == Tool::Text {
                            SetCursor(LoadCursorW(0, IDC_IBEAM));
                            return true;
                        }
                        SetCursor(LoadCursorW(0, cursor_for_mode(st.drag)));
                        return true;
                    }
                }
                false
            });
            if handled {
                1
            } else {
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
        }
        WM_LBUTTONDOWN => {
            let x = loword_i32(lparam);
            let y = hiword_i32(lparam);

            enum MouseAction {
                SpawnText,
                Capture,
                None,
            }

            let swatch_hit = STATE.with(|s| {
                let mut borrow = s.try_borrow_mut().ok()?;
                let st = borrow.as_mut()?;
                if !st.color_picker_open {
                    return None;
                }
                if let Some((cp_rect, swatches)) = color_picker_rects(st) {
                    for (i, sw) in swatches.iter().enumerate() {
                        if sw.contains(x, y) {
                            st.custom_color = PALETTE[i];
                            (st.on_color_changed)(PALETTE[i]);
                            st.color_picker_open = false;
                            st.color_hover = None;
                            queue_dirty_ui(st);
                            st.dirty_pending = false;
                            return Some(st.dirty_rect.take().map(|r| (st.hwnd, r)));
                        }
                    }
                    if cp_rect.contains(x, y) {
                        return Some(None);
                    }
                }
                st.color_picker_open = false;
                st.color_hover = None;
                queue_dirty_ui(st);
                None
            });
            if let Some(maybe_dirty) = swatch_hit {
                if let Some((h, r)) = maybe_dirty {
                    InvalidateRect(h, &r, 0);
                    UpdateWindow(h);
                }
                return 0;
            }

            let clicked_btn = STATE.with(|s| {
                let borrow = s.try_borrow().ok()?;
                let st = borrow.as_ref()?;
                for btn in &st.buttons {
                    if btn.rect.contains(x, y) {
                        return Some(btn.kind);
                    }
                }
                None
            });
            if let Some(kind) = clicked_btn {
                handle_button_click(kind);
                return 0;
            }

            commit_text_edit_standalone();

            let action = STATE.with(|s| {
                let Ok(mut borrow) = s.try_borrow_mut() else {
                    return MouseAction::None;
                };
                let Some(st) = borrow.as_mut() else {
                    return MouseAction::None;
                };
                if st.sel.is_some() && st.tool != Tool::Select {
                    let c = current_color(st);
                    match st.tool {
                        Tool::Text => return MouseAction::SpawnText,
                        Tool::Pen => {
                            st.drag = DragMode::Drawing;
                            st.active_ann = Some(Annotation::Pen {
                                points: vec![(x as f32, y as f32)],
                                color: c,
                                width: 3.0,
                            });
                            return MouseAction::Capture;
                        }
                        Tool::Marker => {
                            st.drag = DragMode::Drawing;
                            st.active_ann = Some(Annotation::Marker {
                                points: vec![(x as f32, y as f32)],
                                color: c,
                                width: 18.0,
                            });
                            return MouseAction::Capture;
                        }
                        Tool::Line => {
                            st.drag = DragMode::Drawing;
                            st.active_ann = Some(Annotation::Line {
                                start: (x as f32, y as f32),
                                end: (x as f32, y as f32),
                                color: c,
                                width: 3.0,
                            });
                            return MouseAction::Capture;
                        }
                        Tool::Arrow => {
                            st.drag = DragMode::Drawing;
                            st.active_ann = Some(Annotation::Arrow {
                                start: (x as f32, y as f32),
                                end: (x as f32, y as f32),
                                color: c,
                                width: 3.5,
                            });
                            return MouseAction::Capture;
                        }
                        Tool::Rect => {
                            st.drag = DragMode::Drawing;
                            st.active_ann = Some(Annotation::Rect {
                                start: (x as f32, y as f32),
                                end: (x as f32, y as f32),
                                color: c,
                                width: 3.0,
                            });
                            return MouseAction::Capture;
                        }
                        Tool::Select => {}
                    }
                }

                if let Some(sel_raw) = st.sel {
                    let r = sel_raw.normalized();
                    let rm = hit_test_resize(r, x, y);
                    if rm != DragMode::None {
                        st.drag = rm;
                        st.drag_start = (x, y);
                        st.sel_origin = r;
                        return MouseAction::Capture;
                    }
                    if r.contains(x, y) {
                        st.drag = DragMode::Moving;
                        st.drag_start = (x, y);
                        st.sel_origin = r;
                        return MouseAction::Capture;
                    }
                }

                // Start fresh selection anywhere across all 3 monitors
                st.sel = Some(RECT::new(x, y, x, y));
                st.annotations.clear();
                st.tool = Tool::Select;
                st.drag = DragMode::Selecting;
                st.drag_start = (x, y);
                queue_dirty_full(st);
                MouseAction::Capture
            });

            match action {
                MouseAction::SpawnText => spawn_text_edit_standalone(x, y),
                MouseAction::Capture => {
                    SetCapture(hwnd);
                }
                MouseAction::None => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            let x = loword_i32(lparam);
            let y = hiword_i32(lparam);
            let immediate = STATE.with(|s| {
                if let Ok(mut borrow) = s.try_borrow_mut() {
                    if let Some(st) = borrow.as_mut() {
                    match st.drag {
                        DragMode::None => {
                            let mut new_cp_hover = None;
                            if st.color_picker_open {
                                if let Some((_, swatches)) = color_picker_rects(st) {
                                    for (i, sw) in swatches.iter().enumerate() {
                                        if sw.contains(x, y) {
                                            new_cp_hover = Some(i);
                                            break;
                                        }
                                    }
                                }
                            }
                            if new_cp_hover != st.color_hover {
                                st.color_hover = new_cp_hover;
                                queue_dirty_ui(st);
                            }

                            let mut new_hover = None;
                            for (i, btn) in st.buttons.iter().enumerate() {
                                if btn.rect.contains(x, y) {
                                    new_hover = Some(i);
                                    break;
                                }
                            }
                            if new_hover != st.hover_btn {
                                st.hover_btn = new_hover;
                                queue_dirty_ui(st);
                            }
                            if new_hover.is_some() || new_cp_hover.is_some() {
                                SetCursor(LoadCursorW(0, IDC_HAND));
                            } else if let Some(sel) = st.sel {
                                if st.tool == Tool::Text {
                                    SetCursor(LoadCursorW(0, IDC_IBEAM));
                                } else if st.tool != Tool::Select {
                                    SetCursor(LoadCursorW(0, IDC_CROSS));
                                } else {
                                    let r = sel.normalized();
                                    let rm = hit_test_resize(r, x, y);
                                    if rm != DragMode::None {
                                        SetCursor(LoadCursorW(0, cursor_for_mode(rm)));
                                    } else if r.contains(x, y) {
                                        SetCursor(LoadCursorW(0, IDC_SIZEALL));
                                    } else {
                                        SetCursor(LoadCursorW(0, IDC_CROSS));
                                    }
                                }
                            }
                        }
                        DragMode::Selecting => {
                            st.sel = Some(RECT::new(st.drag_start.0, st.drag_start.1, x, y));
                            queue_dirty_ui(st);
                        }
                        DragMode::Moving => {
                            let dx = x - st.drag_start.0;
                            let dy = y - st.drag_start.1;
                            let o = st.sel_origin;
                            let w = o.width();
                            let h = o.height();
                            let nl = (o.left + dx).clamp(0, (st.capture.width - w).max(0));
                            let nt = (o.top + dy).clamp(0, (st.capture.height - h).max(0));
                            st.sel = Some(RECT::new(nl, nt, nl + w, nt + h));
                            queue_dirty_ui(st);
                        }
                        DragMode::ResizeNW | DragMode::ResizeN | DragMode::ResizeNE
                        | DragMode::ResizeE | DragMode::ResizeSE | DragMode::ResizeS
                        | DragMode::ResizeSW | DragMode::ResizeW => {
                            let mut r = st.sel_origin;
                            match st.drag {
                                DragMode::ResizeNW => { r.left = x; r.top = y; }
                                DragMode::ResizeN  => { r.top = y; }
                                DragMode::ResizeNE => { r.right = x; r.top = y; }
                                DragMode::ResizeE  => { r.right = x; }
                                DragMode::ResizeSE => { r.right = x; r.bottom = y; }
                                DragMode::ResizeS  => { r.bottom = y; }
                                DragMode::ResizeSW => { r.left = x; r.bottom = y; }
                                DragMode::ResizeW  => { r.left = x; }
                                _ => {}
                            }
                            st.sel = Some(r);
                            queue_dirty_ui(st);
                        }
                        DragMode::Drawing => {
                            if let Some(ref mut ann) = st.active_ann {
                                match ann {
                                    Annotation::Pen { points, .. } | Annotation::Marker { points, .. } => {
                                        points.push((x as f32, y as f32));
                                    }
                                    Annotation::Line { end, .. }
                                    | Annotation::Arrow { end, .. }
                                    | Annotation::Rect { end, .. } => {
                                        *end = (x as f32, y as f32);
                                    }
                                    Annotation::Text { .. } => {}
                                }
                                queue_dirty_ui(st);
                            }
                        }
                    }
                    if st.dirty_pending && st.last_paint.elapsed() >= Duration::from_millis(14) {
                        st.dirty_pending = false;
                        return st.dirty_rect.take();
                    }
                    }
                }
                None
            });
            if let Some(r) = immediate {
                InvalidateRect(hwnd, &r, 0);
                UpdateWindow(hwnd);
            }
            0
        }
        WM_LBUTTONUP => {
            let (need_release, dirty) = STATE.with(|s| {
                let Ok(mut borrow) = s.try_borrow_mut() else {
                    return (false, None);
                };
                let Some(st) = borrow.as_mut() else {
                    return (false, None);
                };
                if st.drag != DragMode::None {
                    if st.drag == DragMode::Drawing {
                        if let Some(ann) = st.active_ann.take() {
                            st.annotations.push(ann);
                            st.ann_anim.push(0.0);
                        }
                    } else if let Some(sel) = st.sel {
                        let n = sel.normalized();
                        if n.width() < 4 || n.height() < 4 {
                            st.sel = None;
                        } else {
                            st.sel = Some(n);
                        }
                    }
                    st.drag = DragMode::None;
                    queue_dirty_ui(st);
                    st.dirty_pending = false;
                    return (true, st.dirty_rect.take());
                }
                (false, None)
            });
            if let Some(r) = dirty {
                InvalidateRect(hwnd, &r, 0);
                UpdateWindow(hwnd);
            }
            if need_release {
                ReleaseCapture();
            }
            0
        }
        WM_RBUTTONUP => {
            close_overlay();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
