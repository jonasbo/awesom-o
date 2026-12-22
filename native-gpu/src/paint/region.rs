use super::*;
use std::cell::RefCell;
use windows::Win32::Graphics::Gdi::*;

// Conservative two-pixel cells keep the Windows hit region outside antialiased edges.
const COLS: usize = 226;
const ROWS: usize = 144;
type Cells = [[u64; 4]; ROWS];
pub(super) struct HitMap {
    tiles: Vec<Vec<(f32, f32)>>,
    cells: RefCell<Cells>,
    previous: RefCell<Option<(Cells, i32, i32)>>,
}
impl HitMap {
    pub fn new(pixels: &[u8]) -> Self {
        let mut tiles = vec![vec![]; pixels.len() / (512 * 320 * 4)];
        for (i, tile) in tiles.iter_mut().enumerate() {
            let origin = (i / 4) * 320 * 2048 + (i % 4) * 512;
            for y in (0..320).step_by(8) {
                for x in (0..512).step_by(12) {
                    if (y..y + 8).any(|row| {
                        (x..(x + 12).min(512))
                            .any(|col| pixels[(origin + row * 2048 + col) * 4 + 3] != 0)
                    }) {
                        tile.push((x as f32 - 250., y as f32 - 156.))
                    }
                }
            }
        }
        Self {
            tiles,
            cells: RefCell::new([[0; 4]; ROWS]),
            previous: RefCell::new(None),
        }
    }
    pub fn reset(&self) {
        *self.cells.borrow_mut() = [[0; 4]; ROWS]
    }
    pub fn tile(&self, m: Mat, i: u32, top: f32, bottom: f32) {
        let mut cells = self.cells.borrow_mut();
        for &(x, y) in &self.tiles[i as usize] {
            if y + 5. >= top && y - 5. <= bottom {
                Self::mark(&mut cells, m, x, y, 7., 5.)
            }
        }
    }
    pub fn rect(&self, m: Mat, x: f32, y: f32, w: f32, h: f32) {
        Self::mark(&mut self.cells.borrow_mut(), m, x, y, w.abs(), h.abs())
    }
    fn mark(cells: &mut Cells, m: Mat, x: f32, y: f32, w: f32, h: f32) {
        let cx = m.0 * x + m.2 * y + m.4;
        let cy = m.1 * x + m.3 * y + m.5;
        let dx = m.0.abs() * w + m.2.abs() * h + 1.5;
        let dy = m.1.abs() * w + m.3.abs() * h + 1.5;
        let left = (((cx - dx) * 0.5) as usize).min(COLS);
        let right = (((cx + dx) * 0.5).ceil() as usize).min(COLS);
        let top = (((cy - dy) * 0.5) as usize).min(ROWS);
        let bottom = (((cy + dy) * 0.5).ceil() as usize).min(ROWS);
        if left >= right {
            return;
        }
        for row in &mut cells[top..bottom] {
            for k in left / 64..=(right - 1) / 64 {
                let lo = left.saturating_sub(64 * k);
                let hi = (right - 64 * k).min(64);
                row[k] |= (u64::MAX << lo) & (u64::MAX >> (64 - hi));
            }
        }
    }
    fn spans(cells: &Cells, width: i32, height: i32) -> Vec<RECT> {
        let mut spans = Vec::new();
        for (y, row) in cells.iter().enumerate() {
            let at = |x: usize| x < COLS && row[x / 64] & (1 << (x % 64)) != 0;
            let top = (y as i32 * height + 72) / 144;
            let bottom = ((y + 1) as i32 * height + 72) / 144;
            if top == bottom || *row == [0; 4] {
                continue;
            }
            let mut x = 0;
            while x < COLS {
                while x < COLS && !at(x) {
                    x += 1
                }
                let left = (x as i32 * width + 113) / 226;
                while at(x) {
                    x += 1
                }
                let right = (x as i32 * width + 113) / 226;
                if left < right {
                    spans.push(RECT {
                        left,
                        top,
                        right,
                        bottom,
                    })
                }
            }
        }
        spans
    }
    pub unsafe fn apply(&self, hwnd: HWND) -> Fallible<()> {
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r)?;
        let cells = *self.cells.borrow();
        let key = (cells, r.right, r.bottom);
        if self.previous.borrow().as_ref() == Some(&key) {
            return Ok(());
        }
        let spans = Self::spans(&cells, r.right, r.bottom);
        let bytes = std::mem::size_of_val(spans.as_slice());
        let header = std::mem::size_of::<RGNDATAHEADER>();
        // RGNDATA is a DWORD-aligned header followed by ordered, disjoint rectangles.
        let mut storage = vec![0u32; (header + bytes + 4) / 4];
        let base = storage.as_mut_ptr();
        base.cast::<RGNDATAHEADER>().write(RGNDATAHEADER {
            dwSize: header as u32,
            iType: RDH_RECTANGLES,
            nCount: spans.len() as u32,
            nRgnSize: bytes as u32,
            rcBound: r,
        });
        std::ptr::copy_nonoverlapping(spans.as_ptr(), base.byte_add(header).cast(), spans.len());
        let region = if spans.is_empty() {
            CreateRectRgn(0, 0, 0, 0)
        } else {
            ExtCreateRegion(None, (header + bytes) as u32, base.cast())
        };
        if region.is_invalid() {
            return Err(Error::from_win32().into());
        }
        // On success ownership transfers to USER32.
        if SetWindowRgn(hwnd, region, true) == 0 {
            let _ = DeleteObject(region);
            return Err("Could not apply desktop hit region".into());
        }
        *self.previous.borrow_mut() = Some(key);
        Ok(())
    }
    pub fn check(&self, pixels: &[u8]) -> Fallible<()> {
        let cells = self.cells.borrow();
        for (i, p) in pixels.chunks_exact(4).enumerate() {
            let x = i % 452 / 2;
            let y = i / 452 / 2;
            if p[3] > 2 && cells[y][x / 64] & (1 << (x % 64)) == 0 {
                return Err(format!(
                    "Visible pixel outside hit region at {},{}",
                    i % 452,
                    i / 452
                )
                .into());
            }
        }
        // Project each captured alpha pixel through the same client-size scale.
        for size in [100, 140, 184, 200] {
            let w = 452 * size / 184;
            let h = 288 * size / 184;
            let mut covered = vec![false; (w * h) as usize];
            for span in Self::spans(&cells, w, h) {
                for y in span.top..span.bottom {
                    covered[(y * w + span.left) as usize..(y * w + span.right) as usize].fill(true);
                }
            }
            for (i, p) in pixels.chunks_exact(4).enumerate() {
                if p[3] <= 2 {
                    continue;
                }
                let x = (2 * (i % 452) + 1) * w as usize / 904;
                let y = (2 * (i / 452) + 1) * h as usize / 576;
                if !covered[y * w as usize + x] {
                    return Err(format!("Clipped at {size}px ({x},{y})").into());
                }
            }
        }
        Ok(())
    }
}
#[test]
fn scaled_region_keeps_empty_space_open() {
    let mut cells = [[0; 4]; ROWS];
    HitMap::mark(
        &mut cells,
        Mat(1., 0., 0., 1., 0., 0.),
        226.,
        180.,
        60.,
        84.,
    );
    for w in [245, 344, 452, 491] {
        let spans = HitMap::spans(&cells, w, 288);
        assert!(!spans.is_empty());
        assert!(spans
            .iter()
            .all(|r| r.left > 0 && r.right < w && r.top > 0 && r.bottom <= 288));
        assert!(spans
            .iter()
            .any(|r| r.left < w / 2 && r.right > w / 2 && r.top <= 180 && r.bottom > 180))
    }
}
