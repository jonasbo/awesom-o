//! Props for the shows, his hats, and the instruments on his chest.
use super::*;

type Point = (f32, f32);
/// Marker strokes in a box of 1 by 1.4.
fn strokes(c: char) -> &'static [&'static [Point]] {
    match c {
        'B' => &[
            &[
                (0., 0.),
                (0., 1.4),
                (0.7, 1.3),
                (0.8, 1.),
                (0.6, 0.72),
                (0., 0.68),
            ],
            &[(0., 0.), (0.6, 0.05), (0.7, 0.35), (0.5, 0.68)],
        ],
        'D' => &[&[
            (0., 0.),
            (0., 1.4),
            (0.6, 1.2),
            (0.8, 0.7),
            (0.6, 0.2),
            (0., 0.),
        ]],
        'E' => &[
            &[(0.8, 0.), (0., 0.05), (0., 1.4), (0.8, 1.35)],
            &[(0., 0.7), (0.6, 0.66)],
        ],
        'H' => &[
            &[(0., 0.), (0.03, 1.4)],
            &[(0.8, 0.), (0.77, 1.4)],
            &[(0., 0.72), (0.8, 0.66)],
        ],
        'I' => &[&[(0.4, 0.), (0.4, 1.4)]],
        'L' => &[&[(0., 0.), (0., 1.38), (0.75, 1.35)]],
        'O' => &[&[
            (0.4, 0.),
            (0.1, 0.25),
            (0., 0.7),
            (0.12, 1.2),
            (0.42, 1.4),
            (0.72, 1.18),
            (0.82, 0.7),
            (0.7, 0.22),
            (0.4, 0.),
        ]],
        'P' => &[&[
            (0., 1.4),
            (0., 0.),
            (0.6, 0.05),
            (0.78, 0.4),
            (0.6, 0.75),
            (0., 0.8),
        ]],
        'R' => &[
            &[
                (0., 1.4),
                (0., 0.),
                (0.6, 0.05),
                (0.76, 0.38),
                (0.6, 0.7),
                (0., 0.75),
            ],
            &[(0.35, 0.75), (0.8, 1.4)],
        ],
        'U' => &[&[
            (0., 0.),
            (0.02, 1.),
            (0.2, 1.36),
            (0.55, 1.36),
            (0.76, 1.),
            (0.8, 0.),
        ]],
        '?' => &[
            &[
                (0.05, 0.3),
                (0.25, 0.02),
                (0.6, 0.04),
                (0.78, 0.35),
                (0.42, 0.7),
                (0.4, 0.98),
            ],
            &[(0.4, 1.34), (0.4, 1.4)],
        ],
        '.' => &[&[(0.1, 1.34), (0.1, 1.4)]],
        _ => &[],
    }
}
impl Painter {
    unsafe fn marker(&self, m: Mat, text: &str, size: f32, width: f32, rgb: u32) {
        let step = size * 1.25;
        let left = -(text.chars().count() as f32 * step - 0.45 * size) / 2.;
        for (i, c) in text.chars().enumerate() {
            let at = |p: Point| (left + i as f32 * step + p.0 * size, (p.1 - 0.7) * size);
            for stroke in strokes(c) {
                for pair in stroke.windows(2) {
                    self.pen(m, at(pair[0]), at(pair[1]), width, rgb, 1.)
                }
            }
        }
    }
    /// A line with round ends.
    unsafe fn pen(&self, m: Mat, a: Point, b: Point, width: f32, rgb: u32, alpha: f32) {
        self.set(m);
        self.hits.rect(
            m,
            (a.0 + b.0) / 2.,
            (a.1 + b.1) / 2.,
            ((a.0 - b.0).abs() + width) / 2.,
            ((a.1 - b.1).abs() + width) / 2.,
        );
        self.brush.SetColor(&color(rgb, alpha));
        self.rt.DrawLine(
            D2D_POINT_2F { x: a.0, y: a.1 },
            D2D_POINT_2F { x: b.0, y: b.1 },
            &self.brush,
            width,
            &self.stroke,
        );
    }
    unsafe fn glow(&self, m: Mat, x: f32, y: f32, r: f32, rgb: u32, alpha: f32) {
        self.set(m);
        self.hits.rect(m, x, y, r, r);
        self.brush.SetColor(&color(rgb, alpha));
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x, y },
                radiusX: r,
                radiusY: r,
            },
            &self.brush,
        );
    }
    /// A filled polygon.
    unsafe fn shape(&self, m: Mat, points: &[Point], rgb: u32) -> windows::core::Result<()> {
        let path = self.fac.CreatePathGeometry()?;
        let sink = path.Open()?;
        let list: Vec<_> = points.iter().map(|&(x, y)| D2D_POINT_2F { x, y }).collect();
        sink.BeginFigure(list[0], D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLines(&list[1..]);
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close()?;
        self.set(m);
        self.brush.SetColor(&color(rgb, 1.));
        self.rt.FillGeometry(&path, &self.brush, None);
        for (a, b, y, half) in spans(points) {
            self.hits
                .rect(m, (a + b) / 2., y, (b - a) / 2. + 1., half + 1.)
        }
        Ok(())
    }
    /// The needle shows the used part of an agent limit, and the buttons what the agents do.
    pub(super) unsafe fn instruments(&self, chest: Mat, gauge: f32, lamps: [bool; 3], t: f32) {
        // Hide the printed needle.
        let pivot = (104., 71.);
        let at = |angle: f32, r: f32| {
            let (s, c) = angle.to_radians().sin_cos();
            (pivot.0 + c * r, pivot.1 - s * r)
        };
        self.line(chest, at(56., 14.), at(56., 37.), 6., 0xf2c591);
        self.line(chest, at(56., 36.), at(56., 47.), 6., 0xe85f38);
        // The red zone starts at 80 percent.
        let tremble = if gauge >= 0.95 {
            (t * 31.).sin() * 1.6
        } else {
            0.
        };
        let angle = 145. - 97.5 * gauge.clamp(0., 1.) + tremble;
        self.pen(chest, at(angle, 13.), at(angle, 43.), 3., 0x33261f, 1.);
        if !lamps.contains(&true) {
            return;
        }
        for (i, (on, rgb)) in lamps
            .into_iter()
            .zip([0xff3b2a, 0xffd12e, 0x3dffc0])
            .enumerate()
        {
            let x = -75.7 + 45.4 * i as f32;
            if on {
                let beat = 0.85 + 0.15 * (t * 4.).sin();
                for r in [27., 23., 19.] {
                    self.glow(chest, x, 50.7, r, rgb, 0.22 * beat)
                }
                self.glow(chest, x, 50.7, 14., rgb, 0.75 * beat);
                self.glow(chest, x - 3., 46.5, 5., 0xffffff, 0.75 * beat)
            } else {
                self.glow(chest, x, 50.7, 17., 0x2b1c14, 0.45)
            }
        }
    }
    /// Someone looks out of the box while his head is off.
    pub(super) unsafe fn stowaway(&self, root: Mat, p: Pose, t: f32) -> windows::core::Result<()> {
        let top = -262. + p.bob * 0.28;
        let up = 52. * ramp(p.slip, 0.45, 0.95);
        let m = root.at(20., top);
        self.dot(m, 0., 4., 118., 13., 0x24170f);
        if up < 1. {
            return Ok(());
        }
        let dome: Vec<_> = (0..=20)
            .map(|i| {
                let a = PI * i as f32 / 20.;
                (-62. * a.cos(), 6. - up * a.sin().powf(0.7))
            })
            .collect();
        self.shape(m, &dome, 0x2f211a)?;
        let shut = motion::pulse(t % 1.1, 0.5, 0.05);
        for d in [-1., 1.] {
            self.dot(
                m,
                d * 21.,
                10. - up * 0.62,
                15.,
                17. * (1. - 0.9 * shut),
                0xfdfbf4,
            );
            self.dot(
                m,
                d * 21. + 5. * (t * 5.).sin(),
                11. - up * 0.62,
                4.5,
                5. * (1. - 0.9 * shut),
                0x18110d,
            )
        }
        Ok(())
    }
    pub(super) unsafe fn cape(&self, root: Mat, p: Pose, t: f32) -> windows::core::Result<()> {
        let wind = |v: f32| 26. * v * (t * 7. - v * 4.).sin();
        let mut left = vec![];
        let mut right = vec![];
        for i in 0..=12 {
            let v = i as f32 / 12.;
            let y = -262. + 236. * v * p.cape;
            let drift = 70. * v * v;
            left.push((-160. - 95. * v + drift + wind(v), y + 0.3 * wind(v)));
            right.push((
                170. + 230. * v + drift + wind(v),
                y - 60. * v - 0.5 * wind(v),
            ));
        }
        let fold = |f: f32| -> Vec<Point> {
            left.iter()
                .zip(&right)
                .map(|(a, b)| (mix(a.0, b.0, f), mix(a.1, b.1, f)))
                .collect()
        };
        for (from, to, rgb) in [
            (0., 1., 0xb3231d),
            (0.06, 0.2, 0xd2382d),
            (0.42, 0.5, 0x8c1814),
            (0.78, 0.93, 0xd2382d),
        ] {
            let mut points = fold(from);
            points.extend(fold(to).into_iter().rev());
            self.shape(root, &points, rgb)?;
        }
        Ok(())
    }
    /// The sign he makes when nobody answers.
    pub(super) unsafe fn sign(&self, root: Mat, p: Pose, t: f32) {
        let m = root
            .at(0., -222. + 8. * (t * 3.).sin())
            .rotate(0.05 * (t * 2.).sin())
            .scale(p.sign, p.sign);
        self.block(m, -172., -72., 344., 144., 0x6b4526);
        self.block(m, -168., -68., 336., 136., 0xdcab70);
        for i in 0..17 {
            self.block(m, -162. + 20. * i as f32, -68., 3., 136., 0xd3a066)
        }
        self.marker(m, "HELLO?", 33., 9., 0x2a1a12);
        for d in [-1., 1.] {
            self.block(
                m.at(d * 152., -62.).rotate(d * 0.7),
                -27.,
                -9.,
                54.,
                18.,
                0xb9b6b0,
            )
        }
    }
    pub(super) unsafe fn knock(&self, root: Mat, p: Pose) {
        if p.tap < 0.35 {
            return;
        }
        let m = root.at(p.tx - 8., p.ty - 6.);
        for i in 0..7 {
            let (s, c) = (PI * (0.95 + 0.18 * i as f32)).sin_cos();
            let (a, b) = (46. + 12. * p.tap, 58. + 34. * p.tap);
            self.pen(m, (a * c, a * s), (b * c, b * s), 6., 0xfff0c9, 1.);
            self.pen(m, (a * c, a * s), (b * c, b * s), 3., 0xb4632c, 1.)
        }
    }
    pub(super) unsafe fn grave(&self, p: Pose, t: f32) -> windows::core::Result<()> {
        let k = 184. / 600.;
        let m = Mat(k, 0., 0., k, 226., 264.)
            .at(-285., 0.)
            .scale(1., p.grave);
        self.dot(m, 0., 2., 118., 13., 0x4a3423);
        for (grow, rgb) in [(5., 0x4d4a48), (0., 0x9a9690)] {
            let mut stone = vec![(-78. - grow, 0.)];
            stone.extend((0..=16).map(|i| {
                let a = PI * i as f32 / 16.;
                (-(78. + grow) * a.cos(), -128. - (62. + grow) * a.sin())
            }));
            stone.push((78. + grow, 0.));
            self.shape(m, &stone, rgb)?;
        }
        self.marker(m.at(0., -140.), "R.I.P.", 18., 5.5, 0x3a3633);
        self.marker(m.at(0., -84.), "BUILD", 20., 6., 0x3a3633);
        // A flower.
        let f = m.at(92., 0.).rotate(0.12 + 0.05 * (t * 1.7).sin());
        self.line(f, (0., 0.), (0., -66.), 5., 0x4e7d3c);
        for i in 0..6 {
            let (s, c) = (TAU * i as f32 / 6.).sin_cos();
            self.dot(f, 13. * c, -76. + 13. * s, 9., 9., 0xf4ede0)
        }
        self.dot(f, 0., -76., 7., 7., 0xf0b439);
        Ok(())
    }
    /// Hats sit on the right of his head, clear of the antenna and the lights.
    pub(super) unsafe fn hat(
        &self,
        head: Mat,
        p: Pose,
        outfit: &str,
        t: f32,
    ) -> windows::core::Result<()> {
        if outfit.is_empty() || p.building > 0.3 {
            return Ok(());
        }
        let (s, c) = p.head.sin_cos();
        let m = head
            .at(62. * c + 10. * s, -104. - 0.067 * 62. * s)
            .rotate(0.13 * c + 0.12 * p.antenna)
            .scale(if c < 0. { -1. } else { 1. }, 1.);
        let sway = 60. * p.antenna + 3. * (t * 2.).sin();
        match outfit {
            "Santa hat" => {
                let mut cone = vec![(-74., 0.), (-60., -52.), (-22., -98.), (30., -122.)];
                cone.extend([(76., -104.), (108. + sway, -58.), (96. + sway, -48.)]);
                cone.extend([(70., -74.), (68., -40.), (76., 0.)]);
                self.shape(m, &cone, 0xc22a22)?;
                self.shape(
                    m,
                    &[
                        (-40., -14.),
                        (-34., -56.),
                        (0., -92.),
                        (-14., -50.),
                        (-14., -14.),
                    ],
                    0xdf4a3c,
                )?;
                self.shape(
                    m,
                    &[(30., -122.), (76., -104.), (60., -92.), (34., -106.)],
                    0x981b17,
                )?;
                for i in 0..9 {
                    let x = -76. + 19. * i as f32;
                    self.dot(m, x, -6., 16., 15., 0xe6ded0)
                }
                for i in 0..9 {
                    let x = -78. + 19. * i as f32;
                    self.dot(m, x, -9., 14., 12., 0xfffaf0)
                }
                self.dot(m, 105. + sway, -44., 19., 19., 0xe6ded0);
                self.dot(m, 103. + sway, -47., 16., 16., 0xfffaf0)
            }
            "Party hat" => {
                let edge = |v: f32| (mix(-56., 0., v), mix(56., 0., v), -142. * v);
                self.shape(m, &[(-56., 0.), (0., -142.), (56., 0.)], 0x258b80)?;
                for (i, rgb) in [0xf0b439, 0xce6c38, 0xf0b439].into_iter().enumerate() {
                    let v = 0.12 + 0.27 * i as f32;
                    let (a, b, y) = edge(v);
                    let (c, d, z) = edge(v + 0.12);
                    self.shape(m, &[(a, y), (b, y - 10.), (d, z - 10.), (c, z)], rgb)?
                }
                for i in 0..9 {
                    let a = PI + PI * i as f32 / 8.;
                    let tip = (30. * a.cos() + sway * 0.2, -142. + 30. * a.sin());
                    let rgb = [0xffe9b0, 0xce6c38, 0x88b48e][i % 3];
                    self.pen(m, (0., -140.), tip, 5., rgb, 1.)
                }
                self.block(m, -58., -5., 116., 8., 0xb9b6b0)
            }
            "Bunny ears" => {
                for d in [-1., 1.] {
                    let ear = m
                        .at(d * 34. - 6., 4.)
                        .rotate(d * 0.14 + 0.006 * sway * (1.4 + d));
                    let oval = |rx: f32, ry: f32| -> Vec<Point> {
                        (0..24)
                            .map(|i| {
                                let (s, c) = (TAU * i as f32 / 24.).sin_cos();
                                (rx * c * (1. - 0.18 * s), -78. + ry * s)
                            })
                            .collect()
                    };
                    self.shape(ear, &oval(28., 80.), 0x8a5a30)?;
                    self.shape(ear, &oval(24., 76.), 0xdcab70)?;
                    self.shape(ear, &oval(12., 56.), 0xf1a7a0)?;
                    self.block(ear.rotate(0.1), -30., -16., 60., 17., 0xb9b6b0)
                }
            }
            "Witch hat" => {
                self.dot(m, 0., -4., 104., 16., 0x221a2b);
                self.dot(m, 0., -8., 100., 13., 0x3a2d49);
                let cone = [
                    (-58., -8.),
                    (-30., -84.),
                    (6., -132.),
                    (62. + sway, -150.),
                    (34., -110.),
                    (40., -66.),
                    (60., -8.),
                ];
                self.shape(m, &cone, 0x2c2138)?;
                self.shape(
                    m,
                    &[(-58., -8.), (-49., -32.), (51., -32.), (60., -8.)],
                    0xce6c38,
                )?;
                self.block(m, -13., -34., 28., 28., 0xf0b439);
                self.block(m, -6., -27., 14., 14., 0xce6c38)
            }
            _ => {}
        }
        Ok(())
    }
}
/// Slices a polygon into thin rows for the click region: left, right, middle and half the height.
fn spans(points: &[Point]) -> Vec<(f32, f32, f32, f32)> {
    const ROWS: usize = 24;
    let low = points.iter().fold(f32::MAX, |a, p| a.min(p.1));
    let high = points.iter().fold(f32::MIN, |a, p| a.max(p.1));
    let step = (high - low) / ROWS as f32;
    (0..ROWS)
        .map(|i| {
            let (top, bottom) = (low + step * i as f32, low + step * (i + 1) as f32);
            let (mut left, mut right) = (f32::MAX, f32::MIN);
            for (i, &a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                // The part of this side that lies in the row.
                let (a, b) = if a.1 <= b.1 { (a, b) } else { (b, a) };
                if b.1 < top || a.1 > bottom {
                    continue;
                }
                for y in [top.max(a.1), bottom.min(b.1)] {
                    let v = if b.1 > a.1 {
                        (y - a.1) / (b.1 - a.1)
                    } else {
                        0.
                    };
                    let x = mix(a.0, b.0, v);
                    left = left.min(x);
                    right = right.max(x)
                }
                if b.1 == a.1 {
                    left = left.min(a.0.min(b.0));
                    right = right.max(a.0.max(b.0))
                }
            }
            (left, right, (top + bottom) / 2., step / 2.)
        })
        .collect()
}
#[test]
fn signs_and_spans() {
    for c in "HELLO?R.I.P.BUILD".chars() {
        assert!(!strokes(c).is_empty(), "{c}")
    }
    let rows = spans(&[(-10., 0.), (10., 0.), (0., 48.)]);
    assert_eq!((rows[0].0, rows[0].1), (-10., 10.));
    assert!(rows[23].1 - rows[23].0 < 2.);
    assert!(rows.iter().all(|r| r.0 <= r.1));
}
