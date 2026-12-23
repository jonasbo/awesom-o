use super::*;
use motion::{mix, ramp, Frame, Pose};
use std::f32::consts::{PI, TAU};
use windows::{
    Foundation::Numerics::Matrix3x2,
    Win32::Graphics::Direct2D::{Common::*, *},
};
#[derive(Clone, Copy)]
struct Mat(f32, f32, f32, f32, f32, f32);
impl Mat {
    fn map(self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) -> Self {
        let Self(u, v, w, z, l, t) = self;
        Self(
            u * a + w * b,
            v * a + z * b,
            u * c + w * d,
            v * c + z * d,
            u * x + w * y + l,
            v * x + z * y + t,
        )
    }
    fn at(self, x: f32, y: f32) -> Self {
        self.map(1., 0., 0., 1., x, y)
    }
    fn scale(self, x: f32, y: f32) -> Self {
        self.map(x, 0., 0., y, 0., 0.)
    }
    fn rotate(self, r: f32) -> Self {
        let (s, c) = r.sin_cos();
        self.map(c, s, -s, c, 0., 0.)
    }
}
mod extras;
mod region;
pub struct Painter {
    fac: ID2D1Factory,
    stroke: ID2D1StrokeStyle,
    hits: region::HitMap,
    rt: ID2D1RenderTarget,
    bitmap: ID2D1Bitmap,
    rail: ID2D1LinearGradientBrush,
    enamel: ID2D1LinearGradientBrush,
    brush: ID2D1SolidColorBrush,
}
fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (rgb >> 16) as f32 / 255.,
        g: ((rgb >> 8) & 255) as f32 / 255.,
        b: (rgb & 255) as f32 / 255.,
        a,
    }
}
impl Painter {
    pub unsafe fn new(surface: &IDXGISurface) -> Fallible<Self> {
        let fac: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let format = D2D1_PIXEL_FORMAT {
            format: FORMAT,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        };
        let rt = fac.CreateDxgiSurfaceRenderTarget(
            surface,
            &D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_HARDWARE,
                pixelFormat: format,
                dpiX: 96.,
                dpiY: 96.,
                ..Default::default()
            },
        )?;
        let mut reader =
            png::Decoder::new(&include_bytes!("../assets/materials.png")[..]).read_info()?;
        let mut data = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut data)?;
        if (info.width, info.height, info.color_type, info.bit_depth)
            != (2048, 3840, png::ColorType::Rgba, png::BitDepth::Eight)
        {
            return Err("Invalid panel texture".into());
        }
        for p in data.chunks_exact_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u16;
            for c in &mut p[..3] {
                *c = ((*c as u16 * a + 127) / 255) as u8
            }
        }
        let bitmap = rt.CreateBitmap(
            D2D_SIZE_U {
                width: info.width,
                height: info.height,
            },
            Some(data.as_ptr().cast()),
            info.width * 4,
            &D2D1_BITMAP_PROPERTIES {
                pixelFormat: format,
                dpiX: 96.,
                dpiY: 96.,
            },
        )?;
        let gradient = |dx: f32, stops: &[(f32, u32)]| {
            let stops: Vec<_> = stops
                .iter()
                .map(|&(position, rgb)| D2D1_GRADIENT_STOP {
                    position,
                    color: color(rgb, 1.),
                })
                .collect();
            let palette =
                rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            rt.CreateLinearGradientBrush(
                &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: D2D_POINT_2F { x: -dx, y: -88. },
                    endPoint: D2D_POINT_2F { x: dx, y: 88. },
                },
                None,
                &palette,
            )
        };
        let rail = gradient(
            18.,
            &[
                (0., 0x62584d),
                (0.15, 0x453e38),
                (0.46, 0x292527),
                (1., 0x15151b),
            ],
        )?;
        let enamel = gradient(
            34.,
            &[
                (0., 0xffedc4),
                (0.24, 0xd7bb8c),
                (0.58, 0xb79a72),
                (1., 0x816549),
            ],
        )?;
        let brush = rt.CreateSolidColorBrush(&color(0, 1.), None)?;
        let stroke = fac.CreateStrokeStyle(
            &D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                miterLimit: 10.,
                ..Default::default()
            },
            None,
        )?;
        Ok(Self {
            fac,
            stroke,
            rt,
            bitmap,
            rail,
            enamel,
            brush,
            hits: region::HitMap::new(&data),
        })
    }
    unsafe fn set(&self, m: Mat) {
        self.rt.SetTransform(&Matrix3x2 {
            M11: m.0,
            M12: m.1,
            M21: m.2,
            M22: m.3,
            M31: m.4,
            M32: m.5,
        })
    }
    unsafe fn tile(&self, m: Mat, i: u32, alpha: f32) {
        self.strip(m, i, alpha, -156., 156.);
    }
    unsafe fn strip(&self, m: Mat, i: u32, alpha: f32, top: f32, bottom: f32) {
        if alpha <= 0. {
            return;
        }
        self.set(m);
        self.hits.tile(m, i, top, bottom);
        let x = (i % 4 * 512) as f32;
        let y = (i / 4 * 320) as f32;
        self.rt.DrawBitmap(
            &self.bitmap,
            Some(&D2D_RECT_F {
                left: -252.,
                top,
                right: 252.,
                bottom,
            }),
            alpha.min(1.),
            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
            Some(&D2D_RECT_F {
                left: x + 4.,
                top: y + 160. + top,
                right: x + 508.,
                bottom: y + 160. + bottom,
            }),
        );
    }
    unsafe fn dot(&self, m: Mat, x: f32, y: f32, rx: f32, ry: f32, rgb: u32) {
        self.set(m);
        self.hits.rect(m, x, y, rx, ry);
        self.brush.SetColor(&color(rgb, 1.));
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x, y },
                radiusX: rx,
                radiusY: ry,
            },
            &self.brush,
        );
    }
    unsafe fn line(&self, m: Mat, a: (f32, f32), b: (f32, f32), width: f32, rgb: u32) {
        self.set(m);
        self.hits.rect(
            m,
            (a.0 + b.0) * 0.5,
            (a.1 + b.1) * 0.5,
            ((a.0 - b.0).abs() + width) * 0.5,
            ((a.1 - b.1).abs() + width) * 0.5,
        );
        self.brush.SetColor(&color(rgb, 1.));
        self.rt.DrawLine(
            D2D_POINT_2F { x: a.0, y: a.1 },
            D2D_POINT_2F { x: b.0, y: b.1 },
            &self.brush,
            width,
            None,
        );
    }
    unsafe fn carton(
        &self,
        m: Mat,
        yaw: f32,
        width: f32,
        depth: f32,
        height: f32,
        tile: u32,
    ) -> Mat {
        let (s, c) = yaw.sin_cos();
        let lid = m.map(c, -0.067 * s, s, 0.067 * c, 0., -height / 2.);
        self.hits.rect(lid, 0., 0., width / 2., depth / 2.);
        self.set(lid);
        self.brush.SetColor(&color(0xedb36f, 1.));
        self.rt.FillRectangle(
            &D2D_RECT_F {
                left: -width / 2.,
                right: width / 2.,
                top: -depth / 2.,
                bottom: depth / 2.,
            },
            &self.brush,
        );
        let front = m.map(c, -0.067 * s, 0., 1., s * depth / 2., c * depth * 0.0335);
        if c.abs() > 0.001 {
            self.tile(
                if c > 0. {
                    front
                } else {
                    m.map(-c, 0.067 * s, 0., 1., -s * depth / 2., -c * depth * 0.0335)
                },
                if c > 0. { tile } else { tile + 2 },
                1.,
            );
        }
        if s.abs() > 0.001 {
            let t = -c * s.signum();
            let flip = if tile == 0 && s < 0. { -1. } else { 1. };
            self.tile(
                m.map(
                    s.abs() * flip,
                    -0.067 * t * flip,
                    0.,
                    1.,
                    t * width / 2.,
                    s.abs() * width * 0.0335,
                ),
                tile + 1,
                1.,
            );
        }
        front
    }
    unsafe fn head(&self, root: Mat, mut p: Pose, name: &str, t: f32, outfit: &str) {
        // When it comes loose, it slides off to the right and hangs on its cable.
        p.tilt += 0.62 * p.slip;
        let (s, c) = p.head.sin_cos();
        let px = 7. * s + 196. * p.slip;
        let py = -370. + p.nod * 0.54 + p.bob * 0.52 - 40. * (PI * p.slip).sin() + 34. * p.slip;
        let m = root.at(px, py).rotate(p.tilt);
        let dx = 177. * p.body.cos() - px;
        let dy = -259. + p.bob * 0.28 - 0.067 * 177. * p.body.sin() - py;
        let u = dx * p.tilt.cos() + dy * p.tilt.sin();
        let v = dy * p.tilt.cos() - dx * p.tilt.sin();
        let mut last = (160. * c, 0.);
        for i in 1..=64 {
            let f = i as f32 / 64.;
            let arc = (PI * f).sin();
            let pt = (
                mix(160. * c, u, f) + c * arc * (28. + 9. * (TAU * f * 8.).cos()),
                v * f + arc * 5. * (TAU * f * 8.).sin(),
            );
            self.line(m, last, pt, 5., 0x302723);
            last = pt;
        }
        let antenna = m
            .at(-170. * c, -86. + 0.067 * 170. * s)
            .rotate(p.antenna * 0.36)
            .scale(if c < 0. { -1. } else { 1. }, 1.);
        if s < 0. {
            self.tile(antenna, 13, 1.)
        }
        let face = self.carton(m, p.head, 324., 210., 212., 0);
        if c > 0.001 {
            for d in [-1., 1.] {
                if p.dream.max(p.doodle) > 0.15 {
                    continue;
                }
                let blink = (p.open * if d < 0. { 1. - p.wink } else { 1. }).clamp(0., 1.);
                let x = d * 66. - 2.;
                let y = 3.;
                self.tile(face.at(x, y), 12, blink * 0.73);
                let eye = face
                    .at(x + p.eye_x * 0.54, y + (p.eye_y + 8. * d * p.focus) * 0.5)
                    .rotate(-d * (0.18 * p.squint + 0.12 * p.typing));
                let arch = p.smile - p.sad;
                let rx = (19.
                    + 9. * arch.abs()
                    + 6. * p.squint
                    + 6. * p.glint
                    + 16. * p.shock
                    + 5. * p.asleep
                    - 5. * d * p.focus)
                    * 0.54;
                let ry = ((42.
                    - 12. * d * p.focus
                    - 10. * p.typing
                    - 34. * p.squint
                    - 39. * p.asleep
                    - 34. * arch.abs()
                    - 7. * p.shock
                    + 4. * p.glint)
                    * blink)
                    .max(2.6)
                    * 0.5;
                if arch.abs() < 0.08 {
                    self.dot(eye, 0., 0., rx, ry, 0xc9ffda)
                } else {
                    for i in -12..=12 {
                        let f = i as f32 / 12.;
                        self.dot(
                            eye,
                            rx * f,
                            arch * blink * 13. * (f * f - 0.48),
                            2.,
                            (ry * (1. - f * f).sqrt()).max(1.),
                            0xc9ffda,
                        )
                    }
                }
                if p.glint > 0.5 && blink > 0.6 && arch.abs() < 0.5 {
                    self.dot(eye, 2., -4., 2., 8., 0x26765c);
                    self.dot(eye, 2., -4., 6., 2., 0x26765c)
                }
            }
        }
        if c > 0.01 {
            let heart = p.doodle.max(p.dream);
            if heart > 0.01 {
                for i in 0..=(100. * heart) as u32 {
                    let a = TAU * i as f32 / 100.;
                    let x = 58. * a.sin().powi(3);
                    let y = -3.6
                        * (13. * a.cos()
                            - 5. * (2. * a).cos()
                            - 2. * (3. * a).cos()
                            - (4. * a).cos());
                    if ((x.abs() - 66.).powi(2) + (y - 3.).powi(2)) < 35. * 35. {
                        self.dot(face, x, y, 4., 4., 0xffcb74)
                    }
                }
            }
            if name == "Scanning" {
                self.tile(face, 40, 1.)
            }
            if name == "Welding" {
                self.tile(face, 39, 1.)
            }
            if p.math > 0.5 {
                for d in [-1., 1.] {
                    let x = d * 66. - 2.;
                    self.dot(face, x, 3., 34., 34., 0x18272a);
                    for col in -1..=1 {
                        for row in -1..=1 {
                            let bit = ((t * 5.) as i32 + row * 7 + col * 13).rem_euclid(5);
                            self.block(
                                face,
                                x + col as f32 * 14. - 3.,
                                row as f32 * 16. - 2.,
                                if bit > 1 { 4. } else { 8. },
                                10.,
                                0x8affc5,
                            );
                        }
                    }
                }
            }
        }
        if s >= 0. {
            self.tile(antenna, 13, 1.)
        }
        let mut lights = [(-104., p.light as u32), (-42., 20)];
        if s > 0. {
            lights.reverse()
        }
        for (x, id) in lights {
            self.tile(
                m.at(x * c + 4. * s, -106. + 0.067 * (4. * c - x * s)),
                id,
                (1. - 0.7 * p.asleep) * p.power,
            );
        }
        if p.building > 0.01 {
            self.tile(
                m.at(0., -91.)
                    .scale((324. * c.abs() + 210. * s.abs()) / 365., 1.),
                41,
                ramp(p.building, 0.48, 1.),
            )
        }
        let _ = self.hat(m, p, outfit, t);
    }
    unsafe fn sleeve(&self, m: Mat, points: [(f32, f32); 4]) -> windows::core::Result<()> {
        let path = self.fac.CreatePathGeometry()?;
        let sink = path.Open()?;
        let [a, b, c, d] = points.map(|(x, y)| D2D_POINT_2F { x, y });
        sink.BeginFigure(a, D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
            point1: b,
            point2: c,
            point3: d,
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        sink.Close()?;
        for i in 0..=20 {
            let t = i as f32 / 20.;
            let u = 1. - t;
            let curve = |a, b, c, d| {
                a * u * u * u + 3. * b * t * u * u + 3. * c * t * t * u + d * t * t * t
            };
            self.hits.rect(
                m,
                curve(a.x, b.x, c.x, d.x),
                curve(a.y, b.y, c.y, d.y),
                26.,
                29.,
            );
        }
        for (width, rgb, x, y, alpha) in [
            (47., 0x311809, 1., 4., 0.35),
            (45., 0x0a0a0e, 0., 0., 1.),
            (40., 0x14151b, -1., -1.8, 1.),
            (32., 0x1c1d23, -2., -4., 1.),
            (21., 0x25262d, -3., -7., 1.),
            (10., 0x303138, -4., -10., 1.),
        ] {
            self.set(m.at(x, y));
            self.brush.SetColor(&color(rgb, alpha));
            self.rt
                .DrawGeometry(&path, &self.brush, width, &self.stroke);
        }
        Ok(())
    }
    unsafe fn radio(&self, grip: Mat, p: Pose) {
        let talk = p.speaking;
        let size = ramp(p.phone, 0., 0.32);
        let angle = 0.11 + p.tilt * 0.65 + 0.025 * talk - 0.68 * (1. - p.phone);
        let m = grip.rotate(angle).scale(size, size).at(-30., -40.);
        // Project the face and the deep battery pack around the wrist as it turns.
        let (s, c) = (0.77 - 0.38 * talk - 0.37 * (1. - p.phone)).sin_cos();
        let face = m.map(c, -0.13 * s, 0., 1., -21. * s, 3. * c);
        let side = face.at(43., 0.).map(s, -0.13 * c, 0., 1., 0., 0.);
        let top = face.at(0., -90.).map(1., 0., s, -0.13 * c, 0., 0.);
        let plate = |mat: Mat, x: f32, y: f32, w: f32, h: f32, r: f32, ink: u32| {
            self.set(mat);
            self.hits.rect(mat, x + w / 2., y + h / 2., w / 2., h / 2.);
            let rect = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x,
                    top: y,
                    right: x + w,
                    bottom: y + h,
                },
                radiusX: r,
                radiusY: r,
            };
            match ink {
                0 => self.rt.FillRoundedRectangle(&rect, &self.rail),
                1 => self.rt.FillRoundedRectangle(&rect, &self.enamel),
                _ => {
                    self.brush.SetColor(&color(ink, 1.));
                    self.rt.FillRoundedRectangle(&rect, &self.brush);
                }
            }
        };
        // Rubber aerial with a sprung tip, knurled collar and volume dial.
        let mast = m
            .at(18., -87.)
            .rotate((1. - p.phone) * -0.19 + 0.17 * p.antenna);
        for (x, y, w, h, r, ink) in [
            (-7., -122., 14., 113., 6., 0x131318),
            (-5., -120., 5., 110., 2., 0x56545a),
            (-9., -123., 18., 15., 6., 0x211e20),
            (-6., -121., 9., 3., 1., 0x88817b),
            (-12., -34., 24., 37., 4., 0x191719),
            (-9., -32., 5., 27., 2., 0x514b46),
            (-14., -10., 28., 10., 2., 0xb37939),
            (-13., -9., 21., 3., 1., 0xffce73),
        ] {
            plate(mast, x, y, w, h, r, ink);
        }
        plate(m, -32., -109., 26., 24., 4., 0x171719);
        for i in 0..4 {
            plate(m, -29. + i as f32 * 6., -107., 3., 13., 1., 0x615852)
        }
        plate(m, -32., -96., 26., 5., 1., 0xe96529);
        plate(top, -43., 0., 86., 42., 2., 0x776452);
        plate(side, -4., -91., 47., 182., 6., 0x191518);
        plate(side, 0., -88., 39., 175., 4., 0);
        plate(side, 5., -87., 4., 173., 1., 0x896e53);
        let side = side.at(0., 25.);
        plate(side, 10., -63., 27., 48., 5., 0x171318);
        plate(side, 12., -61., 23., 42., 4., 0xb93913);
        plate(side, 13., -60., 8., 38., 2., 0xff8c32);
        for i in 0..4 {
            plate(side, 13., -54. + 8. * i as f32, 21., 3., 1., 0x7d2c19)
        }
        plate(face, -45., -92., 90., 184., 7., 0x221b1a);
        plate(face, -42., -89., 84., 177., 6., 1);
        plate(face, -40., -87., 78., 3., 1., 0xffebbd);
        plate(face, -40., -83., 3., 154., 1., 0xeacc9b);
        // Recessed loudspeaker, green LCD and raised rubber keys.
        for i in 0..5 {
            let y = -79. + i as f32 * 8.;
            plate(face, -31., y + 2., 62., 6., 2., 0xf1d3a6);
            plate(face, -31., y, 62., 5., 2., 0x2a211e);
        }
        plate(face, -34., -37., 68., 27., 3., 0x262522);
        plate(face, -30., -33., 60., 19., 2., 0xb2d269);
        for i in 0..5 {
            let h = 4. + i as f32 * 2.5;
            if i as f32 <= 1. + p.signal * 4. {
                plate(face, -26. + i as f32 * 6., -16. - h, 4., h, 0., 0x304423)
            }
        }
        plate(face, 10., -29., 14., 10., 1., 0x384923);
        for row in 0..4 {
            for col in 0..3 {
                let x = -32. + col as f32 * 22.;
                let y = -4. + row as f32 * 17.;
                plate(face, x, y, 18., 14., 3., 0x1d1a1b);
                plate(
                    face,
                    x + 1.,
                    y,
                    16.,
                    10.,
                    2.,
                    match (row, col) {
                        (0, 0) => 0x32825f,
                        (0, 2) => 0xc64822,
                        _ => 0x544d47,
                    },
                );
                plate(face, x + 5., y + 3., 7., 3., 1., 0xf7e6bf);
            }
        }
        for i in 0..3 {
            plate(face, -21., 67. + 5. * i as f32, 42., 2.8, 1., 0x47392d)
        }
        // The palm stays behind the battery. Fingers curl over its edge.
        for i in 0..3 {
            let y = 14. + i as f32 * 16.;
            let x = 9. + (i as f32 - 1.).abs() * 5. - 5. * talk;
            // Reach for the side switch during the reply.
            let press = if i == 0 { talk } else { 0. };
            let bend = -0.15 + 1.52 * press;
            let f = m.at(51., y - 5.).rotate(bend).at(x - 51., 0.);
            let w = 51. - x;
            plate(f, -2., -2., w + 5., 20., 8., 0x201e24);
            plate(f, 0., 0., w, 15., 7., 0x777883);
            plate(f, 0., 0., w - 6., 12., 6., 0xbec0c8);
            plate(f, 4., 1., w - 15., 4., 2., 0xebe6dc);
            plate(f, w - 14., 2., 2., 10., 1., 0x787581);
        }
    }
    unsafe fn arm(&self, m: Mat, p: Pose, d: f32, glove: bool) {
        let (s, c) = p.body.sin_cos();
        let side = d * c;
        let x = side * 163. + 109. * s;
        let y = -195. + p.bob * 0.28 + 0.067 * (109. * c - 163. * d * s);
        let (tap, lift, think) = if d < 0. {
            (p.left, p.wave, p.chin)
        } else {
            (p.right, 0., 0.)
        };
        let tray = p.tray();
        let grip = tray.map_or(0., |q| q.grip);
        let tucked = 1.
            - p.drive
                .max(p.typing)
                .max(p.chin)
                .max(lift)
                .max(p.dangle)
                .max(p.fold)
                .max(p.applause)
                .max(p.paper)
                .max(p.show)
                .max(if d > 0. {
                    grip.max(p.phone)
                        .max(p.sip)
                        .max(p.binoculars)
                        .max(p.inspect)
                        .max(p.wipe)
                } else {
                    p.grip.max(p.point).max(p.balance)
                })
                .max(if d > 0. { p.salute.max(p.raise) } else { 0. })
                .clamp(0., 1.);
        let mut hx = x + side * 23. + s * 41. + p.sway * 0.36;
        let mut hy = y + 7. + 0.36 * p.bob;
        let mut ex = x + side * 35. + s * 26.;
        let mut ey = y + 12.;
        for (t, a, b, u, v) in [
            (
                p.typing,
                d * 60. - 23. + tap * 6. + if d > 0. { 32. * p.undo } else { 0. },
                -186. + tap * 17.,
                d * 145.,
                -205.,
            ),
            (
                think,
                -82. + 32. * p.head.sin(),
                -285. + p.nod + 15. * p.scratch,
                -165.,
                -197.,
            ),
            (if d > 0. { p.chin } else { 0. }, 93., -153., 165., -209.),
            (
                lift,
                -236. + p.wiggle * 24.,
                -382. + p.wiggle * 17.,
                -194.,
                -288.,
            ),
            (
                p.drive,
                x + side * 20. + s * (34. + 8. * d * s),
                y - d * s * 8.,
                x + side * 35. + s * 26.,
                y + 8.,
            ),
            (if d > 0. { p.salute } else { 0. }, 126., -456., 219., -336.),
            (if d > 0. { p.raise } else { 0. }, 220., -391., 195., -269.),
        ] {
            hx = mix(hx, a, t);
            hy = mix(hy, b, t);
            ex = mix(ex, u, t);
            ey = mix(ey, v, t);
        }
        let wrist = d * 0.23 - p.typing * d * 0.54 + think * 3.59 + lift * (2.63 + p.wiggle * 0.36)
            - p.drive * s * 1.12
            - if d > 0. {
                p.salute * 3.5 + p.raise * 2.45
            } else {
                0.
            };
        let mut wrist = wrist;
        let hand = d > 0.;
        let hit = p.contact;
        let side_offset = s * p.drive;
        for (t, a, b, u, v, rotation) in [
            (
                if !hand { p.point } else { 0. },
                -313.,
                -313.,
                -195.,
                -269.,
                wrist + 1.9,
            ),
            (
                p.dangle,
                d * (218. + 17. * p.flap),
                -202. + d * p.flap * 55.,
                ex,
                ey,
                wrist - d * 1.25,
            ),
            (
                p.paper,
                183. * side_offset + d * 110. * (1. - 0.64 * side_offset.abs()),
                -203. + d * 5.,
                ex,
                ey,
                d * 1.52,
            ),
            (
                p.fold,
                x + side * 12. + 54. * s,
                -157. - d * s * 23.,
                x + side * 24.,
                -158. - d * s * 15.,
                -s * 1.3,
            ),
            (
                if hand { p.wipe } else { 0. },
                12. + 76. * p.sweep,
                -394. - 23. * (1. - p.sweep.powi(2)),
                156. + 26. * p.sweep,
                -287.,
                wrist + 2.72 - 0.33 * p.sweep,
            ),
            (
                if !hand { p.balance } else { 0. },
                -236. + 9. * p.twist,
                -266. + 8. * p.twist,
                ex,
                ey,
                PI + 0.1 * p.twist,
            ),
            (
                if hand { p.inspect } else { 0. },
                -59.,
                -226.,
                93.,
                -147.,
                wrist + 1.97 + 0.62 * p.twist,
            ),
            (
                p.show,
                d * 181.,
                -244. + p.squeeze * 8.,
                d * 154.,
                -174.,
                -d * 2.88,
            ),
            (
                p.applause,
                d * mix(124., 22., hit),
                -209. - 8. * hit + p.bob,
                d * mix(157., 122., hit),
                -156. + p.bob,
                d * (PI + 0.22 * (1. - hit)),
            ),
            (
                if !hand { p.grip } else { 0. },
                p.tx,
                p.ty,
                -186.,
                -205.,
                p.angle,
            ),
            (if hand { p.sip } else { 0. }, 202., -296., ex, ey, -1.62),
            (
                p.binoculars,
                157. * p.head.sin() + d * 120. * p.head.cos(),
                -355. + 0.54 * p.nod + 0.52 * p.bob + d * 120. * p.tilt,
                d * 210.,
                -284.,
                d * 2.59,
            ),
        ] {
            hx = mix(hx, a, t);
            hy = mix(hy, b, t);
            ex = mix(ex, u, t);
            ey = mix(ey, v, t);
            wrist = mix(wrist, rotation, t);
        }
        if p.laptop > 0. && p.typing > 0. {
            hx = mix(hx, -221. + d * 13. + tap * 5., p.laptop);
            hy = mix(hy, -158. - d * 5. + tap * 8., p.laptop);
            ex = mix(ex, -107., p.laptop);
            ey = mix(ey, -99., p.laptop);
            wrist = mix(wrist, 1.24, p.laptop);
        }
        let movement = -d * p.pump * (23. + 10. * p.haste);
        let free = 1.
            - p.paper
                .max(p.grip)
                .max(p.fold)
                .max(p.typing)
                .max(p.applause)
                .max(p.show)
                .max(p.wave);
        let swing = movement * s * free;
        hx += swing;
        hy += free * p.drive * (42. - 10. * p.haste - 0.01 * movement * movement);
        ex += swing * 0.52;
        ey += 22. * p.drive * free;
        wrist += 0.59 * s * p.drive * free - swing * 0.012;
        let stride = ramp(s.abs(), 0.47, 0.96) * p.drive * free;
        let forward = 54. + 4. * d * s + 0.52 * movement;
        hx = mix(hx, x + side * 7. + s * forward, stride);
        hy += stride * (-8. * d * s - 0.25 * movement);
        ex = mix(ex, x + s * forward * 0.48, stride);
        ey = mix(ey, y + 10., stride);
        if let Some(tray) = tray {
            if hand {
                let (sin, cos) = tray.angle.sin_cos();
                let gx = (tray.x + 33. * cos + 35. * sin).max(if tray.behind { 209. } else { 48. });
                let gy = tray.y + 33. * sin;
                hx = mix(hx, gx, tray.grip);
                hy = mix(
                    hy,
                    if tray.behind {
                        gy.max(-239.)
                    } else {
                        gy - 35. * cos
                    },
                    tray.grip,
                );
                ex = mix(ex, 136. + 50. * ramp(p.keyboard, 0.23, 0.49), tray.grip);
                ey = mix(ey, -169. - 26. * p.keyboard, tray.grip);
                wrist = mix(wrist, tray.angle, tray.grip);
            } else {
                let catch = ramp(p.keyboard, 0.58, 0.88) - ramp(p.keyboard, 0.88, 1.);
                hx = mix(hx, tray.x - 94., catch);
                hy = mix(hy, tray.y - 18., catch);
            }
        }
        if hand && p.phone > 0. {
            let arc = (PI * p.phone).sin();
            hx = mix(hx, 205. - 62. * p.speaking + 17. * p.tilt, p.phone) + 65. * arc;
            hy = mix(
                hy,
                -302. + 116. * p.speaking + 0.7 * p.nod + 0.52 * p.bob + 35. * arc,
                p.phone,
            );
            ex = mix(ex, 285. - 40. * p.speaking, p.phone);
            ey = mix(ey, -181. + 53. * p.speaking, p.phone);
            wrist = mix(wrist, -2.62 + 0.44 * p.speaking, p.phone);
        }
        wrist -= d * 1.58 * tucked;
        let raised = p.binoculars > 0.02
            || (hand && (p.wipe > 0. || p.salute > 0. || p.phone > 0.))
            || p.typing > 0.45;
        if raised == glove {
            let lip = ramp(s.abs(), 0.25, 0.84)
                * ramp(p.drive.max(p.fold), 0.04, 0.55)
                * ramp(c, -0.35, 0.);
            let wx = hx + 18. * wrist.sin();
            let wy = hy - 18. * wrist.cos();
            let dx = wx - x;
            let dy = wy - y;
            let length = dx.hypot(dy).max(1.);
            let (nx, ny) = (-dy / length, dx / length);
            let bow = 0.39 * length * (((ex - x) * nx + (ey - y) * ny) / 45.).tanh();
            let cx = x + dx * 0.5 + nx * bow;
            let cy = y + dy * 0.5 + ny * bow;
            let ux = mix(
                x + 2. * (cx - x) / 3.,
                x + s * 21f32.min(length * 0.55),
                lip,
            );
            let uy = mix(y + 2. * (cy - y) / 3., y + 1., lip);
            let controls = [
                (x, y),
                (ux, uy),
                ((wx + 2. * cx) / 3., (wy + 2. * cy) / 3.),
                (wx, wy),
            ];
            if self.sleeve(m, controls).is_err() {
                self.line(m, (x, y), (wx, wy), 42., 0x19191b)
            }
            let cuff = m
                .at(hx, hy)
                .rotate(wrist)
                .scale(1. + 0.34 * tucked, 1. - 0.28 * tucked);
            self.block(cuff, -23., -34., 46., 25., 0x1e1e26);
            for i in 0..8 {
                let a = -18. + i as f32 * 5.;
                self.line(cuff, (a, -32.), (a, -13.), 2., 0x0d0e13)
            }
        }
        if !glove {
            return;
        }

        if glove && hand && p.wipe > 0.01 {
            let cloth = m.at(hx, hy).rotate(0.3 * p.sweep).scale(p.wipe, p.wipe);
            self.block(cloth, -42., -39., 84., 78., 0xf5dfaa);
            for i in 0..8 {
                let n = i as f32 * 9. - 36.;
                for d in [-1., 1.] {
                    self.line(cloth, (n, d * 33.), (n + 5., d * 33.), 2., 0x916842);
                    self.line(cloth, (d * 36., n), (d * 36., n + 5.), 2., 0x916842);
                }
            }
        }
        if glove && !hand && p.balance > 0.01 {
            let nut = m
                .at(hx, hy - 54.)
                .rotate(0.26 * p.twist)
                .scale(p.balance, p.balance);
            for i in 0..6 {
                let a = PI * i as f32 / 3.;
                let b = a + PI / 3.;
                self.line(
                    nut,
                    (19. * a.cos(), 19. * a.sin()),
                    (19. * b.cos(), 19. * b.sin()),
                    16.,
                    if i < 3 { 0x935221 } else { 0xffcb88 },
                )
            }
            self.dot(nut, 0., 0., 12., 12., 0x332823);
        }
        {
            let g = m.at(hx, hy).rotate(wrist).scale(d, 1.);
            self.tile(
                g,
                if p.applause > 0.5 {
                    45
                } else if (hand && p.phone > 0.4)
                    || p.squeeze > 0.5
                    || p.paper > 0.6
                    || grip > 0.6
                    || (!hand && p.grip > 0.65)
                {
                    44
                } else if tucked > 0.5 {
                    7
                } else if p.typing > 0.5 || think > 0.5 {
                    9
                } else {
                    8
                },
                1.,
            );
        }
        if hand && p.phone > 0.01 {
            self.radio(m.at(hx, hy), p);
        }
    }
    unsafe fn block(&self, m: Mat, x: f32, y: f32, w: f32, h: f32, rgb: u32) {
        self.set(m);
        self.hits.rect(m, x + w / 2., y + h / 2., w / 2., h / 2.);
        self.brush.SetColor(&color(rgb, 1.));
        self.rt.FillRectangle(
            &D2D_RECT_F {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            },
            &self.brush,
        )
    }
    unsafe fn badge(&self, chest: Mat, source: &str) {
        if source.is_empty() {
            return;
        }
        let m = chest.at(-88., -20.);
        let color = match source {
            "Codex" => 0x9df4d5,
            "Claude" => 0xffb070,
            "Excel" => 0x87e39f,
            "VisualStudio" => 0xd4a0ff,
            "Teams" => 0xbbacff,
            "Git" => 0xff906c,
            "Health" => 0xff6856,
            _ => 0x7bcfff,
        };
        self.block(m, -21., -12., 42., 24., 0x192725);
        match source {
            "Claude" => {
                for i in 0..6 {
                    self.line(
                        m.rotate(i as f32 * PI / 6.),
                        (-10., 0.),
                        (10., 0.),
                        2.5,
                        color,
                    )
                }
            }
            "Codex" => {
                self.line(m, (-13., -7.), (-4., 0.), 3.8, color);
                self.line(m, (-4., 0.), (-13., 7.), 3.8, color);
                self.line(m, (-1., 7.), (12., 7.), 3.5, color)
            }
            _ => {
                let bits = match source {
                    "Excel" => [17, 10, 4, 10, 17],
                    "Teams" => [31, 4, 4, 4, 4],
                    "Outlook" | "Browser" => [14, 17, 17, 17, 14],
                    "VisualStudio" | "VSCode" => [17, 17, 17, 10, 4],
                    "Mail" => [17, 27, 21, 17, 17],
                    "Health" => [4, 4, 31, 4, 4],
                    "Git" => [14, 16, 23, 17, 14],
                    _ => [4, 4, 4, 0, 4],
                };
                for (y, row) in bits.iter().enumerate() {
                    for x in 0..5 {
                        if row & (16 >> x) != 0 {
                            self.block(m, x as f32 * 4. - 10., y as f32 * 3.5 - 9., 4., 3.5, color)
                        }
                    }
                }
            }
        }
    }
    unsafe fn terminal(&self, m: Mat, t: f32) {
        let (history, current) = terminal_lines(t);
        for (text, y, color) in [(history, -62., 0x49c685), (current, -32., 0x79ff9f)] {
            for (col, ch) in text.bytes().enumerate() {
                for (row, bits) in glyph(ch).into_iter().enumerate() {
                    for x in 0..3 {
                        if bits & (4 >> x) != 0 {
                            self.block(
                                m,
                                -100. + col as f32 * 17. + x as f32 * 4.25,
                                y + row as f32 * 4.6,
                                4.35,
                                4.7,
                                color,
                            );
                        }
                    }
                }
            }
        }
        if t % 0.8 < 0.52 {
            self.block(
                m,
                -100. + current.len() as f32 * 17.,
                -13.,
                13.,
                5.,
                0x9bffb5,
            );
        }
    }
    unsafe fn beacon(&self, m: Mat, t: f32) {
        let sweep = (5. * t).sin();
        for d in [-1., 1.] {
            for i in 0..50 {
                let u = i as f32 / 50.;
                let x = (58. + 150. * u) * d;
                let y = mix(-39., -88., u);
                let bottom = mix(-22., -8., u);
                self.hits
                    .rect(m, x, (y + bottom) / 2., 2., (bottom - y) / 2.);
                self.set(m);
                self.brush.SetColor(&color(
                    0xff5734,
                    (0.53 + 0.43 * d * sweep) * 0.85 * (1. - u),
                ));
                self.rt.DrawLine(
                    D2D_POINT_2F { x, y },
                    D2D_POINT_2F { x, y: bottom },
                    &self.brush,
                    3.2,
                    None,
                );
            }
        }
        self.set(m);
        self.hits.rect(m, 0., -33., 62., 47.);
        for (inset, rgb) in [(0., 0x3e2016), (5., 0x9b2214), (10., 0xe33c1e)] {
            self.brush.SetColor(&color(rgb, 1.));
            self.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: -60. + inset,
                        right: 60. - inset,
                        top: -74. + inset,
                        bottom: 9.,
                    },
                    radiusX: 34. - inset,
                    radiusY: 34. - inset,
                },
                &self.brush,
            );
            self.block(m, -60. + inset, -39., 120. - 2. * inset, 45., rgb);
        }
        self.dot(m, sweep * 41., -29., 14., 28., 0xffe9ac);
        self.block(m, -62., 1., 124., 16., 0x431e12);
        self.block(m, -59., 4., 118., 6., 0xb37951);
    }
    unsafe fn props(&self, m: Mat, frame: &Frame) {
        let p = frame.p;
        let name = frame.name;
        let t = frame.time;
        let u = t % 4.;
        if p.building > 0.01 {
            // Keep the workbench on the ground while he steps aside.
            let base = Mat(184. / 600., 0., 0., 184. / 600., 226., 264.).at(-235., -111.);
            let u = p.build_time / p.building % 4.;
            let opacity = ramp(p.building, 0.48, 1.);
            self.strip(base, 34, opacity, 48., 156.);
            for i in 0..3 {
                let j = i as f32;
                let a = ramp(u, 0.66 * j, 0.6 + 0.66 * j);
                let y = 48. - 48. * j;
                if a < 0.015 {
                    continue;
                }
                self.strip(
                    base.at(0., -89. * (1. - a)),
                    34,
                    opacity * a * (1. - ramp(u, 3.33, 4.)),
                    if i == 2 { -156. } else { y - 48. },
                    y,
                );
            }
        }
        let mint = 0x84f6cb;
        if p.laptop > 0.01 {
            // The carton and hinge share a floor anchor, independent of body sway.
            let k = 184. / 600.;
            let desk = Mat(k, 0., 0., k, 226., 264.)
                .at(-203., 0.)
                .scale(p.laptop, p.laptop)
                .at(0., -136.);
            // Project the same rotated footprint for the lid, keyboard and carton.
            let (across, rise, depth, drop) = (0.19, -0.075, 1.15, 0.012);
            let deck = desk.map(across, rise, depth, drop, 0., -4.);
            let front = desk.map(
                depth,
                drop,
                0.,
                1.,
                -135. * across - 10. * depth,
                -4. - 135. * rise - 10. * drop,
            );
            let side = desk.map(
                across,
                rise,
                0.,
                1.,
                -135. * across + 150. * depth,
                -4. - 135. * rise + 150. * drop,
            );
            // The near bottom edge stays on the same baseline as his feet.
            let height = (140. + 135. * rise - 150. * drop) / 116.;
            let front = front.scale(1., height);
            let side = side.scale(1., height);
            self.dot(desk, 81., 135., 132., 11., 0x39271b);
            self.block(front, 0., 0., 160., 116., 0x60402a);
            self.block(front, 3., 3., 155., 109., 0xc58b51);
            self.block(side, 0., 0., 270., 116., 0x50311e);
            self.block(side, 3., 3., 263., 109., 0x946035);
            for (wall, w) in [(front, 160.), (side, 270.)] {
                self.block(wall, 2., 4., w - 4., 5., 0x704526);
                self.block(wall, 2., 12., w - 4., 2., 0xe0ab70);
                self.block(wall, 2., 99., w - 4., 3., 0x734423);
            }
            self.block(front, 63., 0., 34., 113., 0xe2b778);
            self.block(front, 78., 0., 3., 112., 0xb5864e);
            self.block(front, 13., 53., 42., 34., 0xf5dfb6);
            for x in [17., 22., 30., 34., 41., 47.] {
                self.block(front, x, 58., 3., 21., 0x493326);
            }
            for x in [65., 137.] {
                self.line(side, (x, 79.), (x, 36.), 10., 0x34251b);
                for d in [-1., 1.] {
                    self.line(side, (x, 35.), (x + d * 25., 51.), 9., 0x34251b);
                }
            }
            self.block(side, 30., 83., 142., 5., 0x34251b);
            self.block(deck, -135., -10., 270., 160., 0xe0ac72);
            self.block(deck, -130., -3., 260., 148., 0x533926);
            let laptop = desk.map(across, rise, 0.19, 1., -3.42, -22.);
            let tile = if matches!(name, "Coding" | "Focus") {
                27
            } else {
                28
            };
            self.strip(laptop, tile, 1., -156., 18.);

            self.block(deck, -126., 0., 252., 140., 0x302722);
            self.block(deck, -123., 3., 246., 128., 0x93775c);
            for i in 0..10 {
                for j in 0..4 {
                    self.block(
                        deck,
                        -111. + i as f32 * 23.,
                        11. + j as f32 * 23.,
                        19.,
                        18.,
                        0x262623,
                    );
                }
            }
            self.block(deck, -58., 104., 116., 18., 0x393735);
            {
                self.block(laptop, -108., -67., 216., 66., 0x0e2427);
                if matches!(name, "Coding" | "Focus") {
                    for i in 0..5 {
                        let j = (i + (t * 4.) as i32) % 7;
                        self.block(
                            laptop,
                            -101. + (j % 3) as f32 * 7.,
                            -61. + 11. * i as f32,
                            54. + 97. * (j as f32 * 77.).sin().abs(),
                            5.,
                            if j % 3 == 0 { 0xec9950 } else { mint },
                        );
                    }
                } else {
                    self.terminal(laptop, t);
                }
            }
        }

        if p.scan > 0.01 {
            let end = -409. + 136. * (3. * t).sin();
            self.hits.rect(m, -311., -409., 224., 200.);
            for j in -9..=9 {
                self.set(m);
                self.brush.SetColor(&color(0x2cbfaf, 0.18 * p.scan));
                self.rt.DrawLine(
                    D2D_POINT_2F {
                        x: -92.,
                        y: -398. + p.eye_y,
                    },
                    D2D_POINT_2F {
                        x: -530.,
                        y: end + 6. * j as f32,
                    },
                    &self.brush,
                    5.,
                    None,
                );
            }
            self.line(m, (-530., end - 58.), (-530., end + 58.), 4., 0x139c91);
        }
        let side = p.body.sin() * p.drive;
        let item = m.at(183. * side, 0.).scale(1. - 0.64 * side.abs(), 1.);
        if (p.paper > 0.01 || p.catch_sheet > 0.01)
            && !matches!(name, "Package" | "Mail" | "Meeting" | "Sign")
        {
            let fly = if p.catch_sheet > 0. && p.file == 0. {
                1. - p.paper
            } else {
                0.
            };
            self.tile(
                item.at(272. * fly, -195. - 545. * fly * fly + 52. * p.file)
                    .rotate(1.35 * fly)
                    .scale(1., (1. - p.file).max(0.001)),
                21,
                p.paper.max(p.catch_sheet),
            );
        }
        if p.news > 0.1 {
            let paper = m.at(0., -195.).rotate(-0.08);
            self.block(paper, -99., -74., 198., 148., 0xf6edd6);
            self.block(paper, -81., -57., 162., 15., 0x40372a);
            for j in 0..3 {
                for i in 0..9 {
                    self.block(
                        paper,
                        j as f32 * 56. - 82.,
                        i as f32 * 9. - 19.,
                        46. - (i % 4) as f32 * 3.,
                        4.,
                        0x40372a,
                    )
                }
            }
            self.block(paper, -27., -19., 49., 42., 0x85796a)
        }
        if p.projection > 0.01 {
            self.tile(m.at(-373., -325.), 22, p.projection)
        }
        match name {
            "Celebrating" | "Brake" => {
                for i in 0..62 {
                    let j = i as f32;
                    let age = t - 0.36 - (j % 3.) * 1.1;
                    if !(0. ..=1.5).contains(&age) {
                        continue;
                    }
                    let dir = if i % 2 == 0 { -1. } else { 1. };
                    let (x, y, rgb) = if name == "Brake" {
                        (
                            -84. - 250. * age * (j * 7.).sin(),
                            -24. - 65. * (age * PI).sin().abs() * j.sin().abs(),
                            0xb9936d,
                        )
                    } else {
                        (
                            dir * (176. + age * (50. + 142. * j.sin().abs())),
                            -318. - age * (370. + 210. * (j * 4.).cos()) + 500. * age * age,
                            [0xce6c38, 0x258b80, 0xf0b439, 0x88b48e][i % 4],
                        )
                    };
                    if y < 0. {
                        self.block(m.at(x, y).rotate(j + age * 9.), -5., -9., 10., 18., rgb)
                    }
                }
            }
            "Mail" => {
                let fly = 1. - ramp(t, 0.08, 0.92);
                let read = ramp(t, 1.5, 1.96) - ramp(t, 2.7, 3.15);
                let stow = ramp(t, 3.22, 3.82);
                let mail = m
                    .at(
                        -530. * fly,
                        -193. - 238. * fly - 38. * (PI * fly).sin() + 29. * stow,
                    )
                    .rotate(-0.94 * fly + 0.22 * (fly * TAU).sin());
                self.tile(mail, 23, ramp(t, 0., 0.18) * (1. - stow));
                self.tile(mail, 24, read)
            }
            "Meeting" => {
                let ring = ramp(t, 0.36, 0.71) - ramp(t, 2.5, 2.9);
                let clock = m
                    .at(-4., -180. + 41. * (1. - p.paper))
                    .rotate(0.086 * ring * (t * 24.).sin());
                self.tile(clock, 25, p.paper);
                if ring > 0.1 {
                    for d in [-1., 1.] {
                        for i in [0., 1.] {
                            self.line(
                                clock,
                                (d * (108. + 11. * i), -94. + 16. * i),
                                (d * (133. + 16. * i), -116. + 27. * i),
                                8. * ring,
                                0x8354b6,
                            )
                        }
                    }
                }
                if p.paper > 0.5 {
                    self.line(
                        clock,
                        (0., 0.),
                        (52. * (4. * t).sin(), -52. * (4. * t).cos()),
                        5.,
                        0xd23e2c,
                    )
                }
            }
            "Alarm" => {
                let warning = m.at(-11., -212. + p.bob);
                self.tile(warning, 26, 1.);
                self.beacon(warning.at(12., -315. + p.nod).rotate(p.tilt), t)
            }
            "Debugging" => {
                let v = t % 6.;
                let grab = ramp(v, 2.81, 3.07);
                self.tile(m.at(-262., -350.), 30, 1. - ramp(v, 0.8, 1.48));
                let x = mix(
                    -170. - 93. * ramp(v, 0.32, 1.35) + 49. * ramp(v, 2.08, 2.77),
                    -215.,
                    grab,
                );
                let y = mix(-30. - 6. * (v * 31.).sin().abs(), p.ty + 34., grab);
                self.tile(
                    m.at(x, y).rotate(0.14 * (v * 26.).sin()),
                    46,
                    1. - ramp(v, 4.48, 4.94),
                );
            }
            "Testing" | "Passed" | "Failed" => {
                let i = match name {
                    "Passed" => 32,
                    "Failed" => 33,
                    _ => 31,
                };
                self.tile(m.at(-295., -113.), i, 1.);
                if i == 31 || t < 0.36 {
                    for j in 0..3 {
                        self.dot(
                            m,
                            -351. + 55. * j as f32,
                            -89.,
                            16.,
                            16.,
                            if (t * 6.) as i32 % 3 == j {
                                0xec9950
                            } else {
                                0x465855
                            },
                        )
                    }
                }
                if i == 33 {
                    for j in 0..13 {
                        let a = t - 0.36 - j as f32 * 0.058;
                        if a > 0. && a < 1.55 {
                            self.set(m);
                            self.brush
                                .SetColor(&color(0x655f57, 0.53 * (1. - a / 1.55)));
                            self.hits.rect(
                                m,
                                -288. + 34. * (j as f32 * 8.).sin() * a,
                                -185. - a * 116.,
                                12. + 23. * a,
                                15. + 23. * a,
                            );
                            self.rt.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F {
                                        x: -288. + 34. * (j as f32 * 8.).sin() * a,
                                        y: -185. - a * 116.,
                                    },
                                    radiusX: 12. + 23. * a,
                                    radiusY: 15. + 23. * a,
                                },
                                &self.brush,
                            );
                        }
                    }
                }
            }
            "Welding" | "Wiring" | "Building" | "Packing" => {
                if name == "Packing" {
                    let shut = ramp(u, 1.73, 2.69) - ramp(u, 3.3, 3.99);
                    self.tile(m.at(-305., -136.), 35, 1. - shut);
                    self.tile(m.at(-305., -136.), 36, shut)
                } else {
                    if name != "Building" {
                        self.tile(m.at(-305., -111.), 34, 1.)
                    }
                }
                if name == "Wiring" {
                    let mut last = (-378., -83.);
                    for i in 1..=24 {
                        let v = i as f32 / 24.;
                        let end = (
                            mix(-378., p.tx, v),
                            mix(-83., p.ty + 30., v) + 90. * (PI * v).sin(),
                        );
                        self.line(m, last, end, 9., 0xf38740);
                        last = end
                    }
                }
                if name == "Welding" {
                    let x = p.tx - 29.;
                    let y = p.ty + 48.;
                    self.line(m, (p.tx, p.ty), (x, y), 10., 0x312c29);
                    self.tile(m.at(x, y).scale(1.4, 1.4), 12, 1.);
                    self.dot(m, x, y, 14., 14., 0xefffff);
                    for i in 0..16 {
                        let j = i as f32;
                        let v = (t * 3. + j * 0.19) % 1.;
                        let at = |q: f32| {
                            (
                                x + 138. * (j * 77.).sin() * q,
                                y - 172. * (j * 41.).cos().abs() * q + 140. * q * q,
                            )
                        };
                        self.line(
                            m,
                            at(v),
                            at(v + 0.092),
                            7. * (1. - v),
                            if i % 2 == 0 { 0xff7623 } else { 0xffce45 },
                        )
                    }
                }
            }
            "Deploy" | "Report" => {
                let v = if name == "Report" { 2.45 - t } else { t };
                let door = ramp(v, 0., 0.44) - ramp(v, 1.15, 1.75);
                if door > 0. {
                    self.block(m, -81., -273., 151., 121., 0x172e30);
                    let h = 19. * (1. - door);
                    for j in 0..6 {
                        let y = -273. + j as f32 * h;
                        self.block(m, -80., y, 149., h.max(2.), 0x39291f);
                        if h > 4. {
                            self.block(m, -78., y + 2., 145., h - 4., 0xad6b3b);
                            self.block(m, -77., y + 2., 143., 1., 0xf5c091);
                            for x in [-71., 60.] {
                                self.dot(m, x, y + 9., 3., 3., 0xecdbb9)
                            }
                        }
                    }
                }
                let out = ramp(v, 0.33, 1.19);
                let ride = ramp(v, 1.1, 2.65);
                let dx = -29. - 207. * out - 320. * ride;
                let dy = -211. + 162. * out * out - 29. * (PI * out).sin();
                self.tile(
                    m.at(dx, dy),
                    if name == "Report" { 43 } else { 42 },
                    ramp(v, 0.14, 0.46) * (1. - ramp(v, 2.24, 2.65)),
                )
            }
            "Monitoring" => {
                self.tile(m.at(-326., -150.), 37, 1.);
                self.block(
                    m,
                    -427. + 62. * (1. + (t * 2.).sin()),
                    -152.,
                    68.,
                    8.,
                    0xec9950,
                )
            }
            "Package" => self.tile(item.at(0., -199.), 38, p.paper),
            "Sign" => self.sign(m, p, t),
            _ => {}
        }
    }
    pub unsafe fn hit_region(&self, hwnd: HWND) -> Fallible<()> {
        self.hits.apply(hwnd)
    }
    // Anchor the cloud to the desktop while the overlay travels.
    unsafe fn dust(&self, age: f32, origin: Mat, braking: bool) {
        if !(0. ..=1.3).contains(&age) {
            return;
        }
        let rand = |i: i32| ((i as f64 * 415.7).sin() * 43758.5).rem_euclid(1.) as f32;
        self.set(origin);
        for i in 1..=54 {
            let fleck = i % 3 == 0;
            let life = if fleck {
                0.32 + rand(i) * 0.27
            } else {
                0.52 + rand(i) * 0.46
            };
            let t = (age - rand(i + 57) * 0.28) / life;
            if !(0. ..1.).contains(&t) {
                continue;
            }
            let dir = if braking && i % 4 == 0 { -1. } else { 1. };
            let x = (if i % 2 == 1 { 78. } else { -97. })
                - (if braking { 55. } else { 90. }) * rand(i + 67)
                + dir * (80. + rand(i + 117) * 240.) * t * (2. - t);
            let y = if fleck {
                -4. * t * (1. - t) * (14. + rand(i + 213) * 76.)
            } else {
                -t * (26. + rand(i + 218) * 125.)
            };
            let r = if fleck {
                2. + rand(i + 44) * 5.
            } else {
                (14. + rand(i + 44) * 35.) * (0.45 + t)
            };
            let rgb = if fleck {
                0x886041
            } else if i % 2 == 1 {
                0xb59a79
            } else {
                0x967859
            };
            let layers = if fleck { 1 } else { 6 };
            self.hits.rect(origin, x, y, r, r);
            self.brush.SetColor(&color(
                rgb,
                (if fleck { 0.85 } else { 0.09 }) * (1. - t).powf(1.4),
            ));
            for n in 1..=layers {
                let radius = r * n as f32 / layers as f32;
                self.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x, y },
                        radiusX: radius,
                        radiusY: radius,
                    },
                    &self.brush,
                );
            }
        }
    }
    pub unsafe fn draw(&self, frame: &Frame) -> Fallible<()> {
        let p = frame.p;
        let k = 184. / 600.;
        let scale = k * (1. + p.z * 0.00019);
        let floor = Mat(scale, 0., 0., scale, 226. + p.x * k, 264. + p.z * k * 0.115);
        self.hits.reset();
        self.rt.BeginDraw();
        self.set(Mat(1., 0., 0., 1., 0., 0.));
        self.rt.Clear(None);
        if let Some((left, right)) = frame.clip {
            self.rt.PushAxisAlignedClip(
                &D2D_RECT_F {
                    left,
                    top: 0.,
                    right,
                    bottom: 288.,
                },
                D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }
        if let Some((side, offset, braking)) = frame.dust {
            self.dust(
                frame.time - if braking { 0.83 } else { 0.735 },
                Mat(-side * k, 0., 0., k, 226. - offset * k, 264.),
                braking,
            );
        }
        self.tile(floor.scale(1. - p.lift * 0.002, 1.), 11, 1.);
        for f in frame.feet {
            self.tile(
                floor
                    .at(f.x, f.z * 0.067 - f.up - p.lift - f.angle.abs() * 38.)
                    .rotate(f.angle - 0.18 * f.sign * ramp(p.lift, 0., 60.)),
                6,
                1.,
            );
        }
        if let Some(q) = p.tray().filter(|q| q.behind) {
            self.tile(
                floor.at(q.x, q.y - p.lift - frame.hop).rotate(q.angle),
                10,
                1.,
            )
        }
        let root = floor
            .at(0., -p.lift - frame.hop - 88.)
            .rotate(p.lean)
            .at(0., 88.);
        if p.grave > 0.01 {
            self.grave(p, frame.time)?
        }
        if p.cape > 0.01 {
            self.cape(root, p, frame.time)?
        }
        let far = if p.body.sin() > 0. { 1. } else { -1. };
        let rear = p.body.cos() < 0.;
        if rear {
            for d in [far, -far] {
                self.arm(root, p, d, false);
                self.arm(root, p, d, true)
            }
        }
        let chest = self.carton(
            root.at(0., -158. + p.bob * 0.28),
            p.body,
            386.,
            218.,
            202.,
            3,
        );
        if !rear {
            self.badge(chest, frame.badge);
            self.instruments(chest, frame.gauge, frame.lamps, frame.time)
        }
        if p.slip > 0.02 {
            self.stowaway(root, p, frame.time)?
        }
        let overlap = p.drive.max(p.fold) > 0.5
            && p.paper == 0.
            && p.keyboard == 0.
            && p.wave == 0.
            && p.raise == 0.;
        if !rear {
            self.arm(root, p, far, false);
            if overlap {
                self.arm(root, p, far, true)
            }
            self.arm(root, p, -far, false);
        }
        if let Some(q) = p.tray().filter(|q| !q.behind) {
            self.tile(root.at(q.x, q.y).rotate(q.angle), 10, 1.)
        }
        self.head(root, p, frame.name, frame.time, frame.outfit);
        if p.binoculars > 0.01 {
            let view = root
                .at(7. * p.head.sin(), -370. + 0.54 * p.nod + 0.52 * p.bob)
                .rotate(p.tilt)
                .at(150. * p.head.sin(), 3. + 60. * (1. - p.binoculars))
                .scale(p.head.cos(), 1.);
            self.tile(view, 29, p.binoculars);
        }
        let bug = frame.name == "Debugging" && frame.time % 6. > 2.95;
        if !bug {
            self.props(root, frame)
        }
        if !rear {
            if !overlap {
                self.arm(root, p, far, true)
            }
            self.arm(root, p, -far, true);
        }
        self.knock(root, p);
        if bug {
            self.props(root, frame)
        }
        if frame.clip.is_some() {
            self.rt.PopAxisAlignedClip()
        }
        self.rt.EndDraw(None, None)?;
        Ok(())
    }
}

// Read back the companion surface only for the explicit smoke test.
pub unsafe fn capture(
    painter: &Painter,
    dev: &ID3D11Device,
    ctx: &ID3D11DeviceContext,
    back: &ID3D11Texture2D,
    mode: usize,
) -> Fallible<()> {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    back.GetDesc(&mut desc);
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    desc.MiscFlags = 0;
    let mut staging = None;
    dev.CreateTexture2D(&desc, None, Some(&mut staging))?;
    let tex = staging.unwrap();
    ctx.CopyResource(&tex, back);
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    ctx.Map(&tex, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
    let mut data = Vec::new();
    for i in 0..desc.Height {
        let row = std::slice::from_raw_parts(
            (mapped.pData as *const u8).add((i * mapped.RowPitch) as usize),
            desc.Width as usize * 4,
        );
        data.extend_from_slice(row);
    }
    ctx.Unmap(&tex, 0);
    painter
        .hits
        .check(&data)
        .map_err(|e| format!("Action {mode}: {e}"))?;
    for p in data.chunks_exact_mut(4) {
        p.swap(0, 2);
        let a = p[3] as u32;
        if a > 0 {
            for c in &mut p[..3] {
                *c = (*c as u32 * 255 / a).min(255) as u8
            }
        }
    }
    if data.chunks_exact(4).filter(|p| p[3] > 128).count() < 5000 {
        return Err("Missing GPU frame".into());
    }
    std::fs::create_dir_all("target")?;
    let mut enc = png::Encoder::new(
        std::fs::File::create(format!("target/live{mode}.png"))?,
        desc.Width,
        desc.Height,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&data)?;
    Ok(())
}

// One character per alternating hand tap, followed by a short hold.
fn terminal_lines(t: f32) -> (&'static str, &'static str) {
    const LINES: [&str; 6] = [
        ">RUN TESTS",
        ">TESTS OK",
        ">BUILD APP",
        ">BUILD OK",
        ">SYNC DATA",
        ">SYNC OK",
    ];
    let beat = ((t * 23. / PI) + 0.5) as usize;
    let line = (beat / 13) % LINES.len();
    let command = LINES[line];
    (
        LINES[(line + LINES.len() - 1) % LINES.len()],
        &command[..(1 + beat % 13).min(command.len())],
    )
}

fn glyph(ch: u8) -> [u8; 5] {
    match ch {
        b'>' => [4, 2, 1, 2, 4],
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [3, 4, 4, 4, 3],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'I' => [7, 2, 2, 2, 7],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'P' => [6, 5, 6, 4, 4],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [3, 4, 2, 1, 6],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'Y' => [5, 5, 2, 2, 2],
        _ => [0; 5],
    }
}

#[test]
fn terminal_types_and_scrolls() {
    assert_eq!(terminal_lines(0.).1, ">");
    assert_eq!(terminal_lines(0.5).1, ">RUN ");
    assert_eq!(terminal_lines(1.3).1, ">RUN TESTS");
    assert_eq!(terminal_lines(1.8), (">RUN TESTS", ">"));
    for step in 0..78 {
        let (_, line) = terminal_lines(step as f32 * PI / 23.);
        assert!(line.len() <= 11);
        assert!(line.bytes().all(|c| c == b' ' || glyph(c) != [0; 5]));
    }
}
