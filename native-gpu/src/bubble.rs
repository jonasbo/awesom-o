//! The speech bubble: a small cardboard label above his head that lets clicks through.
use crate::{desktop, Fallible};
use windows::{
    core::*,
    Win32::{
        Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};
const PAPER: u32 = 0xfff3dc;
const EDGE: u32 = 0x5b3a1e;
const INK: u32 = 0x38261a;

/// Where the tail comes out, and how far along that side.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tail {
    Down(i32),
    Left(i32),
    Right(i32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: i32,
    y: i32,
    tail: Tail,
}
/// Above his head if there is room on the screen, else beside it.
fn spot(robot: RECT, area: RECT, w: i32, h: i32, hat: bool, pad: i32) -> Spot {
    let k = (robot.right - robot.left) as f32 / 452.;
    let px = |v: f32| (v * k).round() as i32;
    let center = robot.left + px(226.);
    let fit = |v: i32, low: i32, high: i32| v.clamp(low, high.max(low));
    let y = robot.top + px(if hat { 52. } else { 84. }) - h;
    if y >= area.top {
        let x = fit(center - w * 2 / 3, area.left, area.right - w);
        let tip = fit(center - x, pad * 2, w - pad * 2);
        return Spot {
            x,
            y,
            tail: Tail::Down(tip),
        };
    }
    let face = robot.top + px(150.);
    let y = fit(face - h / 2, area.top, area.bottom - h);
    let tip = fit(face - y, pad * 2, h - pad * 2);
    let left = center - px(84.) - w;
    if left >= area.left {
        Spot {
            x: left,
            y,
            tail: Tail::Right(tip),
        }
    } else {
        Spot {
            x: center + px(84.),
            y,
            tail: Tail::Left(tip),
        }
    }
}
/// Distance to the outline, negative inside. The tail leaves the box at an angle.
fn distance(x: f32, y: f32, w: f32, h: f32, pad: f32, tail: Tail) -> f32 {
    let r = pad * 0.8;
    let qx = (x - w / 2.).abs() - (w / 2. - pad - r);
    let qy = (y - h / 2.).abs() - (h / 2. - pad - r);
    let square = qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - r;
    // Turn all tails into one that points down from (tip, 0).
    let (along, out) = match tail {
        Tail::Down(t) => (x - t as f32, y - (h - pad - 2.)),
        Tail::Right(t) => (y - t as f32, x - (w - pad - 2.)),
        Tail::Left(t) => (y - t as f32, pad + 2. - x),
    };
    let half = pad * 0.65 * (1. - out / pad);
    // It starts well inside, so no edge runs across its root.
    let tail = ((along.abs() - half) * 0.84).max(-out - pad).max(out - pad);
    square.min(tail)
}
#[derive(Default)]
pub struct Bubble {
    window: HWND,
    unseen: Option<bool>,
    shown: Option<(String, i32, Tail)>,
    size: (i32, i32),
    measured: Option<(String, i32)>,
    at: (i32, i32),
}
impl Bubble {
    unsafe fn window(&mut self) -> Fallible<HWND> {
        if self.window.is_invalid() {
            let instance: HINSTANCE = GetModuleHandleW(None)?.into();
            let class = w!("AwesomoBubble");
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            });
            self.window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!("AWESOM-O says"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                instance,
                None,
            )?;
        }
        Ok(self.window)
    }
    pub unsafe fn hide(&mut self) {
        if self.shown.take().is_some() {
            let _ = ShowWindow(self.window, SW_HIDE);
        }
    }
    /// Shows the words next to the robot and follows him.
    pub unsafe fn update(&mut self, robot: HWND, words: Option<&str>, hat: bool) -> Fallible<()> {
        let Some(words) = words.filter(|w| !w.is_empty() && IsWindowVisible(robot).as_bool())
        else {
            self.hide();
            return Ok(());
        };
        let mut r = RECT::default();
        GetWindowRect(robot, &mut r)?;
        let mut m = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let feet = POINT {
            x: (r.left + r.right) / 2,
            y: r.bottom - 24,
        };
        GetMonitorInfoW(MonitorFromPoint(feet, MONITOR_DEFAULTTONEAREST), &mut m).ok()?;
        // Small robots still speak in readable letters.
        let font = ((r.right - r.left) * 16 / 452).clamp(14, 18);
        if self
            .measured
            .as_ref()
            .is_none_or(|(t, f)| t != words || *f != font)
        {
            self.size = measure(words, font)?;
            self.measured = Some((words.into(), font));
        }
        let (w, h) = self.size;
        let place = spot(r, m.rcWork, w, h, hat, font);
        let window = self.window()?;
        desktop::veil(window, &mut self.unseen);
        let same = self
            .shown
            .as_ref()
            .is_some_and(|(t, f, tail)| t == words && *f == font && *tail == place.tail);
        if same && self.at == (place.x, place.y) {
            return Ok(());
        }
        if !same {
            let pixels = paint(words, font, w, h, place.tail)?;
            upload(window, &pixels, w, h, place)?;
            self.shown = Some((words.into(), font, place.tail));
        }
        self.at = (place.x, place.y);
        SetWindowPos(
            window,
            if desktop::on_top() {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            place.x,
            place.y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )?;
        Ok(())
    }
}
impl Drop for Bubble {
    fn drop(&mut self) {
        if !self.window.is_invalid() {
            unsafe {
                let _ = DestroyWindow(self.window);
            }
        }
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, msg, w, l)
}
/// A memory canvas with the label's font selected.
struct Canvas {
    dc: HDC,
    font: HFONT,
    old: HGDIOBJ,
}
impl Canvas {
    unsafe fn new(size: i32) -> Fallible<Self> {
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return Err("No drawing surface for the speech bubble".into());
        }
        let font = CreateFontW(
            -size,
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            1,
            0,
            0,
            // Grayscale edges, as the label has no fixed background.
            4,
            0,
            w!("Segoe UI"),
        );
        let old = SelectObject(dc, font);
        Ok(Self { dc, font, old })
    }
    unsafe fn text(&self, words: &str, r: &mut RECT, flags: DRAW_TEXT_FORMAT) {
        let mut text: Vec<u16> = words.encode_utf16().collect();
        DrawTextW(self.dc, &mut text, r, DT_WORDBREAK | DT_NOPREFIX | flags);
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.font);
            let _ = DeleteDC(self.dc);
        }
    }
}
/// The bubble has a margin of one letter for the tail, and one more inside its edge.
unsafe fn measure(words: &str, font: i32) -> Fallible<(i32, i32)> {
    let mut r = RECT {
        right: font * 17,
        ..Default::default()
    };
    Canvas::new(font)?.text(words, &mut r, DT_CALCRECT);
    Ok((r.right + font * 4, r.bottom + font * 3 + font / 2))
}
/// Premultiplied BGRA pixels.
unsafe fn paint(words: &str, font: i32, w: i32, h: i32, tail: Tail) -> Fallible<Vec<u32>> {
    let canvas = Canvas::new(font)?;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bitmap = CreateDIBSection(canvas.dc, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
    let old = SelectObject(canvas.dc, bitmap);
    let count = (w * h) as usize;
    std::slice::from_raw_parts_mut(bits.cast::<u32>(), count).fill(PAPER);
    let _ = SetBkMode(canvas.dc, TRANSPARENT);
    let _ = SetTextColor(canvas.dc, COLORREF(INK.swap_bytes() >> 8));
    let mut r = RECT {
        left: font * 2,
        top: font * 7 / 4,
        right: w - font * 2 + 2,
        bottom: h,
    };
    canvas.text(words, &mut r, DRAW_TEXT_FORMAT(0));
    let _ = GdiFlush();
    let mut pixels = std::slice::from_raw_parts(bits.cast::<u32>(), count).to_vec();
    SelectObject(canvas.dc, old);
    let _ = DeleteObject(bitmap);
    for (i, p) in pixels.iter_mut().enumerate() {
        let (x, y) = (i as i32 % w, i as i32 / w);
        let d = distance(
            x as f32 + 0.5,
            y as f32 + 0.5,
            w as f32,
            h as f32,
            font as f32,
            tail,
        );
        let alpha = (0.5 - d).clamp(0., 1.);
        let edge = (d + 2.5).clamp(0., 1.);
        *p = [16, 8, 0].iter().fold((alpha * 255.) as u32, |all, shift| {
            let part = |c: u32| (c >> shift & 255) as f32;
            let c = part(*p) * (1. - edge) + part(EDGE) * edge;
            all << 8 | (c * alpha) as u32
        });
    }
    Ok(pixels)
}
unsafe fn upload(window: HWND, pixels: &[u32], w: i32, h: i32, place: Spot) -> Fallible<()> {
    let dc = CreateCompatibleDC(None);
    let bitmap = CreateBitmap(w, h, 1, 32, Some(pixels.as_ptr().cast()));
    let old = SelectObject(dc, bitmap);
    let result = UpdateLayeredWindow(
        window,
        None,
        Some(&POINT {
            x: place.x,
            y: place.y,
        }),
        Some(&SIZE { cx: w, cy: h }),
        dc,
        Some(&POINT::default()),
        COLORREF(0),
        Some(&BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        }),
        ULW_ALPHA,
    );
    SelectObject(dc, old);
    let _ = DeleteObject(bitmap);
    let _ = DeleteDC(dc);
    Ok(result?)
}
/// Shows a label next to the robot and takes it away again.
pub unsafe fn smoke(robot: HWND) -> Fallible<()> {
    let mut bubble = Bubble::default();
    bubble.update(robot, Some("Beep. This is a test."), false)?;
    let mut r = RECT::default();
    GetWindowRect(bubble.window, &mut r)?;
    if !IsWindowVisible(bubble.window).as_bool()
        || (r.left, r.top) != bubble.at
        || (r.right - r.left, r.bottom - r.top) != bubble.size
    {
        return Err("The speech bubble is not where it should be".into());
    }
    let mut affinity = 0;
    for window in [robot, bubble.window] {
        GetWindowDisplayAffinity(window, &mut affinity)?;
        if affinity != WDA_EXCLUDEFROMCAPTURE.0 {
            return Err("Screen sharing would show him".into());
        }
    }
    bubble.update(robot, None, false)?;
    if IsWindowVisible(bubble.window).as_bool() {
        return Err("The speech bubble stays".into());
    }
    Ok(())
}
/// Writes labels to target/bubble*.png, for layout checks.
pub unsafe fn capture(words: &[&str]) -> Fallible<()> {
    std::fs::create_dir_all("target")?;
    for (i, words) in words.iter().enumerate() {
        let (w, h) = measure(words, 16)?;
        let tail = [Tail::Down(w * 2 / 3), Tail::Left(h / 2), Tail::Right(h / 2)][i % 3];
        let mut data = vec![];
        for p in paint(words, 16, w, h, tail)? {
            let a = p >> 24;
            for shift in [16, 8, 0] {
                data.push(
                    ((p >> shift & 255) * 255)
                        .checked_div(a)
                        .unwrap_or(0)
                        .min(255) as u8,
                )
            }
            data.push(a as u8)
        }
        let file = std::fs::File::create(format!("target/bubble{i}.png"))?;
        let mut png = png::Encoder::new(file, w as u32, h as u32);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header()?.write_image_data(&data)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const AREA: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    fn robot(x: i32, y: i32) -> RECT {
        RECT {
            left: x,
            top: y,
            right: x + 452,
            bottom: y + 288,
        }
    }
    #[test]
    fn stays_on_the_screen() {
        for x in [-150, 0, 700, 1600] {
            for y in [-60, 40, 760] {
                for (w, h) in [(120, 60), (330, 90), (340, 200)] {
                    let s = spot(robot(x, y), AREA, w, h, false, 16);
                    assert!(s.x >= 0 && s.x + w <= 1920, "{s:?}");
                    assert!(s.y >= 0 && s.y + h <= 1040, "{s:?}");
                }
            }
        }
        let s = spot(robot(700, 700), AREA, 300, 90, false, 16);
        assert_eq!(s.tail, Tail::Down(926 - s.x));
        assert_eq!(s.y + 90, 784);
        let s = spot(robot(700, 0), AREA, 300, 90, false, 16);
        assert!(matches!(s.tail, Tail::Right(_)));
    }
    #[test]
    fn outline_has_a_tail() {
        let d = |x, y| distance(x, y, 200., 80., 16., Tail::Down(120));
        assert!(d(100., 40.) < -10.);
        assert!(d(120., 70.) < 0. && d(60., 70.) > 0.);
        assert!(d(2., 2.) > 0. && d(120., 79.9) > -1.);
    }
}
