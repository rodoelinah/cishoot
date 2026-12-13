#![windows_subsystem = "windows"]

mod capture;
mod clipboard;
mod config;
mod options;
mod overlay;
mod win32;

use std::cell::RefCell;
use std::fs;
use std::ptr;

use config::{format_hotkey, load_config, save_config, Config};
use overlay::CaptureOptions;
use win32::*;

const MAIN_CLASS: &str = "Cishoot.Main";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APP_NAME: &str = "Cishoot";
const HOTKEY_ID: i32 = 1;
const TRAY_ID: u32 = 1;

const IDM_CAPTURE: usize = 1001;
const IDM_OPTIONS: usize = 1002;
const IDM_EXIT: usize = 1099;

thread_local! {
    static CONFIG: RefCell<Config> = RefCell::new(Config::default());
}

static mut MAIN_HWND: HWND = 0;
static mut TRAY_ICON: HICON = 0;
static mut HINSTANCE_GLOBAL: HINSTANCE = 0;
static mut KB_HOOK: isize = 0;

fn get_config() -> Config {
    CONFIG.with(|c| c.borrow().clone())
}

fn set_config(cfg: Config) {
    CONFIG.with(|c| *c.borrow_mut() = cfg);
}

fn on_selection_saved(rect: RECT) {
    let mut cfg = get_config();
    cfg.last_sel = Some(rect);
    if cfg.keep_selection {
        save_config(&cfg);
    }
    set_config(cfg);
}

fn on_color_changed(color: u32) {
    let mut cfg = get_config();
    cfg.draw_color = color;
    save_config(&cfg);
    set_config(cfg);
}

fn exe_path() -> String {
    unsafe {
        let mut buf = vec![0u16; 1024];
        let n = GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

fn autostart_enabled() -> bool {
    unsafe {
        let sub = wide(RUN_KEY);
        let name = wide(APP_NAME);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) != 0 {
            return false;
        }
        let mut typ = 0u32;
        let mut size = 0u32;
        let rc = RegQueryValueExW(
            hkey,
            name.as_ptr(),
            ptr::null_mut(),
            &mut typ,
            ptr::null_mut(),
            &mut size,
        );
        RegCloseKey(hkey);
        rc == 0 && size > 0
    }
}

fn set_autostart(on: bool) {
    unsafe {
        let sub = wide(RUN_KEY);
        let name = wide(APP_NAME);
        let mut hkey: HKEY = 0;
        let mut disp = 0u32;
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            ptr::null(),
            0,
            KEY_SET_VALUE,
            ptr::null(),
            &mut hkey,
            &mut disp,
        ) != 0
        {
            return;
        }
        if on {
            let val = wide(&format!("\"{}\"", exe_path()));
            RegSetValueExW(
                hkey,
                name.as_ptr(),
                0,
                REG_SZ,
                val.as_ptr() as *const u8,
                (val.len() * 2) as u32,
            );
        } else {
            RegDeleteValueW(hkey, name.as_ptr());
        }
        RegCloseKey(hkey);
    }
}

/// Programmatic 16x16 camera/crosshair tray icon (zero external asset dependency).
unsafe fn create_tray_icon() -> HICON {
    let size = 16i32;
    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = size;
    bmi.bmiHeader.biHeight = -size;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits_ptr: *mut std::ffi::c_void = ptr::null_mut();
    let dc = GetDC(0);
    let hbm_color = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, 0, 0);
    ReleaseDC(0, dc);

    if !bits_ptr.is_null() {
        let px = std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (size * size) as usize);
        for y in 0..size {
            for x in 0..size {
                let idx = (y * size + x) as usize;
                let edge = (x == 0 || x == 15) && (y == 0 || y == 15);
                if edge {
                    px[idx] = 0x00_000000;
                    continue;
                }
                let corner_tl = (x == 3 && (3..=6).contains(&y)) || (y == 3 && (3..=6).contains(&x));
                let corner_br = (x == 12 && (9..=12).contains(&y)) || (y == 12 && (9..=12).contains(&x));
                let center = (x == 7 || x == 8) && (y == 7 || y == 8);
                if corner_tl || corner_br {
                    px[idx] = 0xFF_FFFFFF;
                } else if center {
                    px[idx] = 0xFF_38BDF8;
                } else {
                    px[idx] = 0xFF_0F172A;
                }
            }
        }
    }

    let mask_bytes = vec![0u8; (size * 4) as usize];
    let hbm_mask = CreateBitmap(size, size, 1, 1, mask_bytes.as_ptr() as *const std::ffi::c_void);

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

fn tray_tip_text(cfg: &Config) -> String {
    if cfg.hotkey_enabled {
        format!("Cishoot ({})", format_hotkey(cfg.hotkey_mods, cfg.hotkey_vk))
    } else {
        "Cishoot".into()
    }
}

unsafe fn add_tray_icon(hwnd: HWND, icon: HICON, cfg: &Config) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = icon;
    copy_wide_into(&mut nid.szTip, &tray_tip_text(cfg));
    Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn update_tray_tip(cfg: &Config) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = MAIN_HWND;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_TIP;
    copy_wide_into(&mut nid.szTip, &tray_tip_text(cfg));
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

/// Shows a tray balloon notification.
/// Copy/save info balloons (`NIIF_INFO`) respect `cfg.show_notifications`;
/// warnings and errors are always shown.
pub fn notify_balloon(title: String, body: String, flags: u32) {
    if flags == NIIF_INFO && !get_config().show_notifications {
        return;
    }
    notify_balloon_raw(title, body, flags);
}

fn notify_balloon_raw(title: String, body: String, flags: u32) {
    unsafe {
        if MAIN_HWND == 0 {
            return;
        }
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = MAIN_HWND;
        nid.uID = TRAY_ID;
        nid.uFlags = NIF_INFO;
        nid.dwInfoFlags = flags;
        copy_wide_into(&mut nid.szInfoTitle, &title);
        copy_wide_into(&mut nid.szInfo, &body);
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && (wparam == WM_KEYDOWN as usize || wparam == WM_SYSKEYDOWN as usize) {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        let cfg = get_config();
        if cfg.hotkey_enabled && kb.vkCode == cfg.hotkey_vk {
            let ctrl = (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0;
            let alt = (GetAsyncKeyState(VK_MENU) as u16 & 0x8000) != 0;
            let shift = (GetAsyncKeyState(VK_SHIFT) as u16 & 0x8000) != 0;
            let win = (GetAsyncKeyState(0x5B) as u16 & 0x8000) != 0
                || (GetAsyncKeyState(0x5C) as u16 & 0x8000) != 0;
            let mut mods = 0u32;
            if ctrl { mods |= MOD_CONTROL; }
            if alt { mods |= MOD_ALT; }
            if shift { mods |= MOD_SHIFT; }
            if win { mods |= MOD_WIN; }
            if mods == (cfg.hotkey_mods & (MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN)) {
                if MAIN_HWND != 0 && !overlay::is_overlay_open() {
                    PostMessageW(MAIN_HWND, WM_APP_CAPTURE, 0, 0);
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(KB_HOOK, code, wparam, lparam)
}

unsafe fn apply_hotkey(hwnd: HWND, cfg: &Config) -> bool {
    UnregisterHotKey(hwnd, HOTKEY_ID);
    if KB_HOOK != 0 {
        UnhookWindowsHookEx(KB_HOOK);
        KB_HOOK = 0;
    }
    if !cfg.hotkey_enabled {
        return true;
    }
    KB_HOOK = SetWindowsHookExW(WH_KEYBOARD_LL, ll_keyboard_proc, HINSTANCE_GLOBAL, 0);
    let reg_ok = RegisterHotKey(hwnd, HOTKEY_ID, cfg.hotkey_mods | MOD_NOREPEAT, cfg.hotkey_vk) != 0;
    reg_ok || KB_HOOK != 0
}

fn on_options_closed() {
    unsafe {
        if MAIN_HWND != 0 {
            let cfg = get_config();
            let _ = apply_hotkey(MAIN_HWND, &cfg);
        }
    }
}

fn on_options_applied(mut new_cfg: Config, autostart: bool) {
    unsafe {
        let old_cfg = get_config();
        set_autostart(autostart);

        let hk_changed = old_cfg.hotkey_enabled != new_cfg.hotkey_enabled
            || old_cfg.hotkey_mods != new_cfg.hotkey_mods
            || old_cfg.hotkey_vk != new_cfg.hotkey_vk;

        if hk_changed && !apply_hotkey(MAIN_HWND, &new_cfg) {
            let conflict_name = format_hotkey(new_cfg.hotkey_mods, new_cfg.hotkey_vk);
            new_cfg.hotkey_enabled = old_cfg.hotkey_enabled;
            new_cfg.hotkey_mods = old_cfg.hotkey_mods;
            new_cfg.hotkey_vk = old_cfg.hotkey_vk;
            let _ = apply_hotkey(MAIN_HWND, &new_cfg);
            notify_balloon_raw(
                "Cishoot hotkey conflict".into(),
                format!(
                    "{} is already used by another app (e.g. Lightshot/Snipaste). Previous hotkey kept.",
                    conflict_name
                ),
                NIIF_WARNING,
            );
        }

        save_config(&new_cfg);
        update_tray_tip(&new_cfg);
        set_config(new_cfg);
    }
}

unsafe fn start_capture(hwnd: HWND) {
    if overlay::is_overlay_open() {
        return;
    }
    let cfg = get_config();
    let opts = CaptureOptions {
        capture_cursor: cfg.capture_cursor,
        initial_sel: if cfg.keep_selection { cfg.last_sel } else { None },
        save_format: cfg.save_format,
        jpeg_quality: 100,
        save_dir: cfg.save_dir.clone(),
        draw_color: cfg.draw_color,
        on_selection_saved,
        on_color_changed,
    };
    overlay::start_capture_overlay(HINSTANCE_GLOBAL, hwnd, opts, notify_balloon);
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu == 0 {
        return;
    }

    let cfg = get_config();
    let cap_label = if cfg.hotkey_enabled {
        format!("Take screenshot\t{}", format_hotkey(cfg.hotkey_mods, cfg.hotkey_vk))
    } else {
        "Take screenshot".into()
    };

    AppendMenuW(menu, MF_STRING, IDM_CAPTURE, wide(&cap_label).as_ptr());
    SetMenuDefaultItem(menu, IDM_CAPTURE as u32, 0);
    AppendMenuW(menu, MF_STRING, IDM_OPTIONS, wide("Options...").as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, IDM_EXIT, wide("Exit").as_ptr());

    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        ptr::null(),
    );
    DestroyMenu(menu);

    match cmd as usize {
        IDM_CAPTURE => {
            PostMessageW(hwnd, WM_APP_CAPTURE, 0, 0);
        }
        IDM_OPTIONS => {
            // Suspend global hotkey while Options is open so hotkey recorder can capture it
            UnregisterHotKey(hwnd, HOTKEY_ID);
            if KB_HOOK != 0 {
                UnhookWindowsHookEx(KB_HOOK);
                KB_HOOK = 0;
            }
            options::show_options_dialog(
                HINSTANCE_GLOBAL,
                hwnd,
                get_config(),
                autostart_enabled(),
                on_options_applied,
                on_options_closed,
            );
        }
        IDM_EXIT => {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
        _ => {}
    }
}

unsafe extern "system" fn main_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => {
            if wparam as i32 == HOTKEY_ID {
                start_capture(hwnd);
            }
            0
        }
        WM_APP_CAPTURE => {
            start_capture(hwnd);
            0
        }
        WM_TRAYICON => {
            let ev = (lparam & 0xFFFF) as u32;
            if ev == WM_LBUTTONUP {
                PostMessageW(hwnd, WM_APP_CAPTURE, 0, 0);
            } else if ev == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            UnregisterHotKey(hwnd, HOTKEY_ID);
            if KB_HOOK != 0 {
                UnhookWindowsHookEx(KB_HOOK);
                KB_HOOK = 0;
            }
            remove_tray_icon(hwnd);
            if TRAY_ICON != 0 {
                DestroyIcon(TRAY_ICON);
                TRAY_ICON = 0;
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_selftest(owner_hwnd: HWND) -> Result<String, String> {
    use crate::capture::{
        encode_bgra_to_png_hglobal, save_bgra_to_file_with_quality, Annotation, DesktopCapture,
    };
    use crate::clipboard::copy_bgra_reliable;

    let cap = DesktopCapture::capture_virtual_screen(true)?;
    let mut lines = vec![format!(
        "CAPTURE OK (cursor=true): vx={} vy={} size={}x{} bytes={}",
        cap.vx,
        cap.vy,
        cap.width,
        cap.height,
        cap.pixels.len()
    )];

    let cw = cap.width.min(320);
    let ch = cap.height.min(200);
    let sel = RECT::new(0, 0, cw, ch);
    let anns = vec![
        Annotation::Pen {
            points: vec![(10.0, 10.0), (40.0, 30.0), (70.0, 20.0)],
            color: 0xFFFF_3B30,
            width: 3.0,
        },
        Annotation::Marker {
            points: vec![(20.0, 50.0), (140.0, 50.0)],
            color: 0xFFFF_CC00,
            width: 14.0,
        },
        Annotation::Line {
            start: (10.0, 80.0),
            end: (120.0, 110.0),
            color: 0xFF34_C759,
            width: 3.0,
        },
        Annotation::Arrow {
            start: (130.0, 20.0),
            end: (250.0, 90.0),
            color: 0xFF00_7AFF,
            width: 3.5,
        },
        Annotation::Rect {
            start: (150.0, 110.0),
            end: (280.0, 180.0),
            color: 0xFFAF_52DE,
            width: 2.5,
        },
        Annotation::Text {
            pos: (20.0, 140.0),
            text: "Cishoot OK".into(),
            color: 0xFFFF_FFFF,
            size: 18.0,
        },
    ];

    let (bgra, w, h) = cap.compose_region(sel, &anns)?;
    lines.push(format!("COMPOSE OK: {}x{} bytes={}", w, h, bgra.len()));

    unsafe {
        let h_png = encode_bgra_to_png_hglobal(&bgra, w, h)?;
        let sz = GlobalSize(h_png);
        let p = GlobalLock(h_png) as *const u8;
        if p.is_null() || sz < 8 {
            if !p.is_null() {
                GlobalUnlock(h_png);
            }
            GlobalFree(h_png);
            return Err(format!("PNG HGLOBAL invalid: size={}", sz));
        }
        let magic = std::slice::from_raw_parts(p, 8);
        let valid_png = magic == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        GlobalUnlock(h_png);
        GlobalFree(h_png);
        if !valid_png {
            return Err("PNG stream magic header mismatch".into());
        }
        lines.push(format!("PNG_STREAM OK: bytes={} magic=PNG", sz));
    }

    let png_path = std::env::temp_dir().join("cishoot_selftest.png");
    let png_str = png_path.to_string_lossy().to_string();
    save_bgra_to_file_with_quality(&bgra, w, h, &png_str, 100)?;
    let png_bytes = fs::read(&png_path).map_err(|e| format!("read saved png failed: {}", e))?;
    if png_bytes.len() < 8 || &png_bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Saved PNG header invalid".into());
    }
    lines.push(format!("SAVE_PNG OK: {} bytes={}", png_str, png_bytes.len()));

    let jpg_low_path = std::env::temp_dir().join("cishoot_selftest_q20.jpg");
    let jpg_high_path = std::env::temp_dir().join("cishoot_selftest_q95.jpg");
    save_bgra_to_file_with_quality(&bgra, w, h, &jpg_low_path.to_string_lossy(), 20)?;
    save_bgra_to_file_with_quality(&bgra, w, h, &jpg_high_path.to_string_lossy(), 95)?;
    let low_bytes = fs::read(&jpg_low_path).map_err(|e| format!("read jpg q20 failed: {}", e))?;
    let high_bytes = fs::read(&jpg_high_path).map_err(|e| format!("read jpg q95 failed: {}", e))?;
    if low_bytes.len() < 3 || &low_bytes[..2] != b"\xFF\xD8" {
        return Err("Saved JPEG q20 header invalid".into());
    }
    if high_bytes.len() < 3 || &high_bytes[..2] != b"\xFF\xD8" {
        return Err("Saved JPEG q95 header invalid".into());
    }
    if high_bytes.len() <= low_bytes.len() {
        return Err(format!(
            "JPEG quality param did not affect size: q20={} q95={}",
            low_bytes.len(),
            high_bytes.len()
        ));
    }
    lines.push(format!(
        "SAVE_JPEG_QUALITY OK: q20={}B q95={}B",
        low_bytes.len(),
        high_bytes.len()
    ));

    let rep = copy_bgra_reliable(owner_hwnd, &bgra, w, h)?;
    unsafe {
        let cf_png = RegisterClipboardFormatW(wide("PNG").as_ptr());
        let has_dib = IsClipboardFormatAvailable(CF_DIB) != 0;
        let has_png = cf_png != 0 && IsClipboardFormatAvailable(cf_png) != 0;
        if !has_dib || !has_png {
            return Err(format!(
                "Clipboard readback missing format: has_dib={} has_png={}",
                has_dib, has_png
            ));
        }
        lines.push(format!(
            "CLIPBOARD OK: attempts={} wrote_dib={} wrote_png={} seq={}->{} avail_dib={} avail_png={}",
            rep.attempts, rep.wrote_dib, rep.wrote_png, rep.seq_before, rep.seq_after, has_dib, has_png
        ));
    }

    lines.push(format!(
        "HOTKEY_FORMAT OK: F1='{}' CSS='{}'",
        format_hotkey(0, VK_F1),
        format_hotkey(MOD_CONTROL | MOD_SHIFT, VK_S)
    ));

    Ok(lines.join("\n"))
}

fn main() {
    let selftest = std::env::args().any(|a| a == "--selftest");
    unsafe {
        // Per-Monitor DPI Awareness V2 for crisp 1:1 pixels across mixed-DPI 3-monitor setups
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // Initialize STA COM for GetSaveFileNameW shell dialog and OLE/clipboard interop
        let hr_com = CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let com_init_ok = hr_com == 0 || hr_com == 1;

        // Single-instance guard (skip during --selftest so tests run cleanly anytime)
        let _mutex = if !selftest {
            let mutex_name = wide("Local\\CishootSingleInstance");
            let m = CreateMutexW(ptr::null(), 1, mutex_name.as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if com_init_ok {
                    CoUninitialize();
                }
                return;
            }
            m
        } else {
            0
        };

        // Start GDI+
        let gdi_in = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: ptr::null(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        let mut gdi_token: usize = 0;
        if GdiplusStartup(&mut gdi_token, &gdi_in, ptr::null_mut()) != 0 {
            if com_init_ok {
                CoUninitialize();
            }
            return;
        }

        let hinst = GetModuleHandleW(ptr::null());
        HINSTANCE_GLOBAL = hinst;

        let cname = wide(MAIN_CLASS);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: main_proc,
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
        overlay::register_overlay_class(hinst);
        options::register_options_class(hinst);

        let title = wide("Cishoot");
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            cname.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0, 0, 0, 0,
            0, 0, hinst, ptr::null_mut(),
        );
        if hwnd == 0 {
            GdiplusShutdown(gdi_token);
            if com_init_ok {
                CoUninitialize();
            }
            return;
        }
        MAIN_HWND = hwnd;

        if selftest {
            let log_path = std::env::temp_dir().join("cishoot_selftest.log");
            let code = match run_selftest(hwnd) {
                Ok(report) => {
                    let _ = fs::write(&log_path, format!("PASS\n{}\n", report));
                    0
                }
                Err(e) => {
                    let _ = fs::write(&log_path, format!("FAIL\n{}\n", e));
                    1
                }
            };
            DestroyWindow(hwnd);
            GdiplusShutdown(gdi_token);
            if com_init_ok {
                CoUninitialize();
            }
            std::process::exit(code);
        }

        let cfg = load_config();
        set_config(cfg.clone());
        TRAY_ICON = options::create_app_icon(32);
        if TRAY_ICON == 0 {
            TRAY_ICON = create_tray_icon();
        }
        add_tray_icon(hwnd, TRAY_ICON, &cfg);

        if cfg.hotkey_enabled {
            let ok = apply_hotkey(hwnd, &cfg);
            let hk_name = format_hotkey(cfg.hotkey_mods, cfg.hotkey_vk);
            if ok {
                notify_balloon(
                    "Cishoot ready".into(),
                    format!("Press {} to capture all monitors. Reliable DIB+PNG clipboard enabled.", hk_name),
                    NIIF_INFO,
                );
            } else {
                notify_balloon_raw(
                    "Cishoot hotkey conflict".into(),
                    format!("{} is busy (e.g. Lightshot/Snipaste). Open Tray > Options... to pick another hotkey.", hk_name),
                    NIIF_WARNING,
                );
            }
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        GdiplusShutdown(gdi_token);
        if com_init_ok {
            CoUninitialize();
        }
    }
}
