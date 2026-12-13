use std::ffi::c_void;
use std::ptr;

use crate::win32::*;

#[derive(Clone)]
pub enum Annotation {
    Pen {
        points: Vec<(f32, f32)>,
        color: u32,
        width: f32,
    },
    Marker {
        points: Vec<(f32, f32)>,
        color: u32,
        width: f32,
    },
    Line {
        start: (f32, f32),
        end: (f32, f32),
        color: u32,
        width: f32,
    },
    Arrow {
        start: (f32, f32),
        end: (f32, f32),
        color: u32,
        width: f32,
    },
    Rect {
        start: (f32, f32),
        end: (f32, f32),
        color: u32,
        width: f32,
    },
    Text {
        pos: (f32, f32),
        text: String,
        color: u32,
        size: f32,
    },
}

pub struct DesktopCapture {
    pub vx: i32,
    pub vy: i32,
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>, // top-down BGRA (height * width * 4)
    pub hbmp_full: HBITMAP,
    pub hbmp_dim: HBITMAP,
}

impl Drop for DesktopCapture {
    fn drop(&mut self) {
        unsafe {
            if self.hbmp_full != 0 {
                DeleteObject(self.hbmp_full);
            }
            if self.hbmp_dim != 0 {
                DeleteObject(self.hbmp_dim);
            }
        }
    }
}

impl DesktopCapture {
    pub fn capture_virtual_screen(capture_cursor: bool) -> Result<Self, String> {
        unsafe {
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if width <= 0 || height <= 0 {
                return Err("Invalid virtual screen dimensions".into());
            }

            let screen_dc = GetDC(0);
            if screen_dc == 0 {
                return Err("GetDC(0) failed".into());
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc == 0 {
                ReleaseDC(0, screen_dc);
                return Err("CreateCompatibleDC failed".into());
            }

            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = width;
            bmi.bmiHeader.biHeight = -height; // top-down
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB;

            let mut full_bits: *mut c_void = ptr::null_mut();
            let hbmp_full = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut full_bits, 0, 0);
            if hbmp_full == 0 || full_bits.is_null() {
                DeleteDC(mem_dc);
                ReleaseDC(0, screen_dc);
                return Err("CreateDIBSection(full) failed".into());
            }

            let old = SelectObject(mem_dc, hbmp_full);
            let ok = BitBlt(mem_dc, 0, 0, width, height, screen_dc, vx, vy, SRCCOPY | CAPTUREBLT);
            if ok != 0 && capture_cursor {
                let mut ci = CURSORINFO {
                    cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                    flags: 0,
                    hCursor: 0,
                    ptScreenPos: POINT::default(),
                };
                if GetCursorInfo(&mut ci) != 0 && ci.flags == CURSOR_SHOWING && ci.hCursor != 0 {
                    let mut ii = ICONINFO {
                        fIcon: 0,
                        xHotspot: 0,
                        yHotspot: 0,
                        hbmMask: 0,
                        hbmColor: 0,
                    };
                    if GetIconInfo(ci.hCursor, &mut ii) != 0 {
                        let cx = ci.ptScreenPos.x - vx - ii.xHotspot as i32;
                        let cy = ci.ptScreenPos.y - vy - ii.yHotspot as i32;
                        DrawIconEx(mem_dc, cx, cy, ci.hCursor, 0, 0, 0, 0, DI_NORMAL);
                        if ii.hbmColor != 0 {
                            DeleteObject(ii.hbmColor);
                        }
                        if ii.hbmMask != 0 {
                            DeleteObject(ii.hbmMask);
                        }
                    }
                }
            }
            SelectObject(mem_dc, old);

            if ok == 0 {
                DeleteObject(hbmp_full);
                DeleteDC(mem_dc);
                ReleaseDC(0, screen_dc);
                return Err("BitBlt failed".into());
            }

            let byte_len = (width as usize) * (height as usize) * 4;
            let src_slice = std::slice::from_raw_parts(full_bits as *const u8, byte_len);
            let mut pixels = vec![0u8; byte_len];
            pixels.copy_from_slice(src_slice);

            // Force opaque alpha byte on captured desktop pixels
            for chunk in pixels.chunks_exact_mut(4) {
                chunk[3] = 255;
            }
            // Write normalized alpha back into full DIB as well
            let dst_full = std::slice::from_raw_parts_mut(full_bits as *mut u8, byte_len);
            dst_full.copy_from_slice(&pixels);

            // Pre-compute dimmed backdrop for flicker-free overlay rendering across 3 monitors
            let mut dim_bits: *mut c_void = ptr::null_mut();
            let hbmp_dim = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut dim_bits, 0, 0);
            if hbmp_dim != 0 && !dim_bits.is_null() {
                let dst_dim = std::slice::from_raw_parts_mut(dim_bits as *mut u8, byte_len);
                for (d, s) in dst_dim.chunks_exact_mut(4).zip(pixels.chunks_exact(4)) {
                    // Multiply RGB by ~0.48 (shift-based, very fast even on triple 4K)
                    d[0] = (s[0] as u16 * 122 / 256) as u8;
                    d[1] = (s[1] as u16 * 122 / 256) as u8;
                    d[2] = (s[2] as u16 * 122 / 256) as u8;
                    d[3] = 255;
                }
            }

            DeleteDC(mem_dc);
            ReleaseDC(0, screen_dc);

            Ok(Self {
                vx,
                vy,
                width,
                height,
                pixels,
                hbmp_full,
                hbmp_dim,
            })
        }
    }

    pub fn compose_region(&self, sel: RECT, annotations: &[Annotation]) -> Result<(Vec<u8>, i32, i32), String> {
        let r = sel.normalized();
        let x0 = r.left.clamp(0, self.width);
        let y0 = r.top.clamp(0, self.height);
        let x1 = r.right.clamp(0, self.width);
        let y1 = r.bottom.clamp(0, self.height);
        let w = x1 - x0;
        let h = y1 - y0;
        if w <= 0 || h <= 0 {
            return Err("Empty selection".into());
        }

        let src_stride = (self.width as usize) * 4;
        let dst_stride = (w as usize) * 4;
        let mut out = vec![0u8; dst_stride * (h as usize)];
        for row in 0..(h as usize) {
            let s_off = ((y0 as usize) + row) * src_stride + (x0 as usize) * 4;
            let d_off = row * dst_stride;
            out[d_off..d_off + dst_stride].copy_from_slice(&self.pixels[s_off..s_off + dst_stride]);
        }

        if !annotations.is_empty() {
            unsafe {
                let mut bmp: *mut GpBitmap = ptr::null_mut();
                let st = GdipCreateBitmapFromScan0(
                    w,
                    h,
                    dst_stride as i32,
                    PixelFormat32bppARGB,
                    out.as_mut_ptr(),
                    &mut bmp,
                );
                if st == 0 && !bmp.is_null() {
                    let mut g: *mut GpGraphics = ptr::null_mut();
                    if GdipGetImageGraphicsContext(bmp, &mut g) == 0 && !g.is_null() {
                        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
                        GdipSetTextRenderingHint(g, TextRenderingHintAntiAlias);
                        render_annotations(g, annotations, -(x0 as f32), -(y0 as f32));
                        GdipDeleteGraphics(g);
                    }
                    GdipDisposeImage(bmp);
                }
            }
        }

        // Ensure opaque alpha on final output
        for chunk in out.chunks_exact_mut(4) {
            chunk[3] = 255;
        }
        Ok((out, w, h))
    }
}

pub unsafe fn render_annotations(g: *mut GpGraphics, annotations: &[Annotation], ox: f32, oy: f32) {
    for ann in annotations {
        match ann {
            Annotation::Pen { points, color, width } => {
                if points.len() < 2 {
                    continue;
                }
                let mut pen: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(*color, *width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                    GdipSetPenStartCap(pen, LineCapRound);
                    GdipSetPenEndCap(pen, LineCapRound);
                    GdipSetPenLineJoin(pen, LineJoinRound);
                    let pts: Vec<PointF> = points
                        .iter()
                        .map(|(x, y)| PointF { x: x + ox, y: y + oy })
                        .collect();
                    GdipDrawLines(g, pen, pts.as_ptr(), pts.len() as i32);
                    GdipDeletePen(pen);
                }
            }
            Annotation::Marker { points, color, width } => {
                if points.len() < 2 {
                    continue;
                }
                let semi = (*color & 0x00FF_FFFF) | (0x78u32 << 24);
                let mut pen: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(semi, *width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                    GdipSetPenStartCap(pen, LineCapRound);
                    GdipSetPenEndCap(pen, LineCapRound);
                    GdipSetPenLineJoin(pen, LineJoinRound);
                    let pts: Vec<PointF> = points
                        .iter()
                        .map(|(x, y)| PointF { x: x + ox, y: y + oy })
                        .collect();
                    GdipDrawLines(g, pen, pts.as_ptr(), pts.len() as i32);
                    GdipDeletePen(pen);
                }
            }
            Annotation::Line { start, end, color, width } => {
                let mut pen: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(*color, *width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                    GdipSetPenStartCap(pen, LineCapRound);
                    GdipSetPenEndCap(pen, LineCapRound);
                    GdipDrawLine(g, pen, start.0 + ox, start.1 + oy, end.0 + ox, end.1 + oy);
                    GdipDeletePen(pen);
                }
            }
            Annotation::Arrow { start, end, color, width } => {
                let mut pen: *mut GpPen = ptr::null_mut();
                if GdipCreatePen1(*color, *width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                    GdipSetPenStartCap(pen, LineCapRound);
                    let mut cap: *mut GpAdjustableArrowCap = ptr::null_mut();
                    let cap_size = (*width * 1.9).max(5.5);
                    if GdipCreateAdjustableArrowCap(cap_size, cap_size * 0.78, 1, &mut cap) == 0 && !cap.is_null() {
                        GdipSetPenCustomEndCap(pen, cap);
                        GdipDeleteCustomLineCap(cap);
                    }
                    GdipDrawLine(g, pen, start.0 + ox, start.1 + oy, end.0 + ox, end.1 + oy);
                    GdipDeletePen(pen);
                }
            }
            Annotation::Rect { start, end, color, width } => {
                let x = start.0.min(end.0) + ox;
                let y = start.1.min(end.1) + oy;
                let w = (end.0 - start.0).abs();
                let h = (end.1 - start.1).abs();
                if w > 0.5 && h > 0.5 {
                    let mut pen: *mut GpPen = ptr::null_mut();
                    if GdipCreatePen1(*color, *width, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                        GdipSetPenLineJoin(pen, LineJoinRound);
                        GdipDrawRectangle(g, pen, x, y, w, h);
                        GdipDeletePen(pen);
                    }
                }
            }
            Annotation::Text { pos, text, color, size } => {
                if text.is_empty() {
                    continue;
                }
                let fam_name = wide("Segoe UI");
                let mut fam: *mut GpFontFamily = ptr::null_mut();
                if GdipCreateFontFamilyFromName(fam_name.as_ptr(), ptr::null(), &mut fam) == 0 && !fam.is_null() {
                    let mut font: *mut GpFont = ptr::null_mut();
                    if GdipCreateFont(fam, *size, FontStyleBold, UnitPixel, &mut font) == 0 && !font.is_null() {
                        let mut brush: *mut GpBrush = ptr::null_mut();
                        if GdipCreateSolidFill(*color, &mut brush) == 0 && !brush.is_null() {
                            let wtext: Vec<u16> = text.encode_utf16().collect();
                            let rect = RectF {
                                x: pos.0 + ox,
                                y: pos.1 + oy,
                                width: 4000.0,
                                height: 2000.0,
                            };
                            GdipDrawString(
                                g,
                                wtext.as_ptr(),
                                wtext.len() as i32,
                                font,
                                &rect,
                                ptr::null(),
                                brush,
                            );
                            GdipDeleteBrush(brush);
                        }
                        GdipDeleteFont(font);
                    }
                    GdipDeleteFontFamily(fam);
                }
            }
        }
    }
}

pub fn save_bgra_to_file_with_quality(
    bgra: &[u8],
    width: i32,
    height: i32,
    path: &str,
    jpeg_quality: u8,
) -> Result<(), String> {
    let ext = path.rsplit('.').next().unwrap_or("png").to_ascii_lowercase();
    let is_jpeg = ext == "jpg" || ext == "jpeg";
    let clsid = match ext.as_str() {
        "jpg" | "jpeg" => &CLSID_JPEG,
        "bmp" => &CLSID_BMP,
        _ => &CLSID_PNG,
    };
    unsafe {
        let mut bmp: *mut GpBitmap = ptr::null_mut();
        let stride = width * 4;
        let st = GdipCreateBitmapFromScan0(
            width,
            height,
            stride,
            PixelFormat32bppARGB,
            bgra.as_ptr() as *mut u8,
            &mut bmp,
        );
        if st != 0 || bmp.is_null() {
            return Err(format!("GdipCreateBitmapFromScan0 failed: {}", st));
        }
        let wpath = wide(path);
        let mut q_val: u32 = jpeg_quality.clamp(1, 100) as u32;
        let ep = EncoderParameters {
            Count: 1,
            Parameter: [EncoderParameter {
                Guid: ENCODER_QUALITY,
                NumberOfValues: 1,
                Type: EncoderParameterValueTypeLong,
                Value: (&mut q_val as *mut u32) as *mut c_void,
            }],
        };
        let params_ptr = if is_jpeg {
            (&ep as *const EncoderParameters) as *const c_void
        } else {
            ptr::null()
        };
        let save_st = GdipSaveImageToFile(bmp, wpath.as_ptr(), clsid, params_ptr);
        GdipDisposeImage(bmp);
        if save_st != 0 {
            return Err(format!("GdipSaveImageToFile failed: {}", save_st));
        }
        Ok(())
    }
}

pub fn encode_bgra_to_png_hglobal(bgra: &[u8], width: i32, height: i32) -> Result<HGLOBAL, String> {
    unsafe {
        let mut bmp: *mut GpBitmap = ptr::null_mut();
        let stride = width * 4;
        let st = GdipCreateBitmapFromScan0(
            width,
            height,
            stride,
            PixelFormat32bppARGB,
            bgra.as_ptr() as *mut u8,
            &mut bmp,
        );
        if st != 0 || bmp.is_null() {
            return Err(format!("GdipCreateBitmapFromScan0 failed: {}", st));
        }

        let mut stream: *mut c_void = ptr::null_mut();
        let hr = CreateStreamOnHGlobal(0, 0, &mut stream); // fDeleteOnRelease = FALSE so we own HGLOBAL
        if hr != 0 || stream.is_null() {
            GdipDisposeImage(bmp);
            return Err(format!("CreateStreamOnHGlobal failed: 0x{:08X}", hr));
        }

        let save_st = GdipSaveImageToStream(bmp, stream, &CLSID_PNG, ptr::null());
        GdipDisposeImage(bmp);
        if save_st != 0 {
            let mut hg: HGLOBAL = 0;
            let _ = GetHGlobalFromStream(stream, &mut hg);
            com_release(stream);
            if hg != 0 {
                GlobalFree(hg);
            }
            return Err(format!("GdipSaveImageToStream failed: {}", save_st));
        }

        let mut hglobal: HGLOBAL = 0;
        let hr2 = GetHGlobalFromStream(stream, &mut hglobal);
        com_release(stream);
        if hr2 != 0 || hglobal == 0 {
            return Err("GetHGlobalFromStream failed".into());
        }
        Ok(hglobal)
    }
}
