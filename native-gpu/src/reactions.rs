use crate::motion::{pulse, ramp, target, Pose};
use std::f32::consts::{PI, TAU};
pub struct Action(pub &'static str, pub u32, pub f32);
pub const ACTIONS: &[Action] = &[
    Action("Idle", 30, 0.),
    Action("Typing", 60, 0.),
    Action("Thinking", 60, 0.),
    Action("Attention", 60, 0.),
    Action("Success", 60, 2.15),
    Action("Error", 60, 3.8),
    Action("Confused", 60, 3.4),
    Action("Idea", 60, 2.9),
    Action("Scanning", 60, 0.),
    Action("Calculating", 60, 0.),
    Action("Waiting", 60, 0.),
    Action("Warning", 60, 0.),
    Action("Celebrating", 60, 3.7),
    Action("Carrying", 60, 0.),
    Action("Presenting", 60, 0.),
    Action("Pointing", 60, 3.5),
    Action("Salute", 60, 2.3),
    Action("Sleep", 2, 0.),
    Action("Wake", 60, 1.55),
    Action("Goodbye", 60, 2.2),
    Action("Peek", 60, 4.1),
    Action("Catch", 60, 3.6),
    Action("Grip", 60, 3.65),
    Action("Clap", 60, 3.15),
    Action("Mail", 60, 3.95),
    Action("Meeting", 60, 4.05),
    Action("Alarm", 60, 4.05),
    Action("Coding", 60, 0.),
    Action("Terminal", 60, 0.),
    Action("Welding", 60, 0.),
    Action("Wiring", 60, 0.),
    Action("Building", 60, 0.),
    Action("Searching", 60, 0.),
    Action("Debugging", 60, 0.),
    Action("Testing", 60, 0.),
    Action("Passed", 60, 3.35),
    Action("Failed", 60, 3.6),
    Action("Deploy", 60, 3.25),
    Action("Report", 60, 3.6),
    Action("Monitoring", 60, 0.),
    Action("Packing", 60, 0.),
    Action("Package", 60, 3.4),
    Action("Results", 60, 3.2),
    Action("Brake", 60, 2.15),
    Action("Farewell", 60, 2.3),
    Action("Phone", 60, 0.),
    Action("Fetch", 60, 0.),
    Action("Return", 60, 0.),
    Action("Knock", 60, 0.),
    Action("Sign", 60, 0.),
    Action("Funeral", 60, 0.),
    Action("Hero", 60, 0.),
    Action("Slip", 60, 3.6),
    Action("Focus", 30, 0.),
];
pub fn index(name: &str) -> Option<usize> {
    ACTIONS.iter().position(|a| a.0 == name)
}
pub fn light(name: &str) -> f32 {
    match name {
        "Waiting" | "Warning" | "Attention" | "Knock" | "Sign" => 16.,
        "Success" | "Celebrating" | "Wake" | "Passed" | "Report" | "Hero" => 17.,
        "Idea" => 47.,
        "Meeting" => 18.,
        "Mail" => 19.,
        "Error" | "Failed" | "Alarm" | "Sleep" | "Funeral" => 14.,
        "Thinking" | "Scanning" | "Calculating" | "Typing" => 15.,
        "Fetch" | "Return" => 14.,
        _ if index(name).is_some_and(|i| i >= 24) => 15.,
        _ => 14.,
    }
}
fn jump(t: f32, at: f32, width: f32) -> f32 {
    (1. - ((t - at) / width).powi(2)).max(0.)
}
pub fn pose(p: &mut Pose, name: &str, t: f32) {
    let beat = |a, b, c, d| ramp(t, a, b) - ramp(t, c, d);
    let pump = pulse(t, 0.64, 0.15) + 0.65 * pulse(t, 1.15, 0.13);
    let nod = (5. * t).sin();
    match name {
        "Grip" => {
            p.show = 1.;
            p.squeeze = beat(0.35, 0.68, 1.08, 1.38)
                + beat(1.63, 1.84, 2., 2.2)
                + beat(2.42, 2.62, 2.91, 3.33);
            let look = ramp(t, 1.24, 1.68);
            p.head = -0.45 + 0.84 * look;
            p.eye_x = -31. + 62. * look;
            p.eye_y = 30.;
            p.tilt = 0.16 - 0.33 * look;
            p.nod = 6. + 5. * p.squeeze;
            p.smile = ramp(t, 2.83, 3.23);
        }
        "Clap" => {
            p.applause = 1.;
            p.head = -0.08;
            p.body = -0.08;
            for hit in [0.37, 0.83, 1.27, 1.99, 2.43] {
                p.contact += beat(hit - 0.19, hit, hit + 0.055, hit + 0.24);
                p.bob -= 12. * pulse(t, hit + 0.05, 0.09);
                p.nod += 7. * pulse(t, hit + 0.06, 0.1)
            }
            p.smile = 0.9;
            p.tilt = 0.064 * nod;
            p.antenna = 0.15 * p.contact;
        }
        "Success" => {
            p.smile = 1.;
            p.raise = 0.82 + 0.18 * pump;
            p.tilt = -0.12 + 0.09 * nod;
            p.bob = -21. * pulse(t, 0.21, 0.08) - 12. * pulse(t, 0.79, 0.07);
            p.lift = 94. * jump(t, 0.5, 0.24);
            p.wink = pulse(t, 1.63, 0.085);
        }
        "Error" => {
            p.shock = 1. - ramp(t, 0.35, 0.55);
            p.sad = ramp(t, 0.48, 0.8);
            p.tilt += 0.16 * (t * 34.).sin() * beat(0.18, 0.28, 0.59, 0.81);
            p.inspect = beat(0.78, 1.28, 2.4, 2.85);
            p.twist = p.inspect * (t * 12.).sin();
            p.eye_y = 32. * p.inspect;
            p.eye_x = -18. * p.inspect;
            p.nod = 18. * p.sad;
            p.bob = -13. * p.sad;
            p.antenna = -0.44 * p.sad;
        }
        "Confused" => {
            p.focus = 1.;
            p.tilt = 0.36 - 0.7 * beat(0.87, 1.33, 2.05, 2.5);
            p.eye_x = 25. - 51. * beat(0.68, 0.81, 1.85, 2.);
            p.head += 0.34 * (t * 2.7).sin();
            p.dangle = 0.75 * beat(1.7, 2.2, 2.96, 3.38);
            p.flap = 0.16 * nod;
        }
        "Idea" => {
            let aha = ramp(t, 0.6, 0.81);
            p.chin = 1. - aha;
            p.glint = aha;
            p.raise = aha;
            p.eye_y = -26.;
            p.tilt = 0.28 - 0.43 * aha;
            p.nod = 14. - 24. * aha;
            p.antenna = -0.53 * pulse(t, 0.57, 0.13);
            p.bob = -18. * pulse(t, 0.53, 0.13) + 12. * pulse(t, 0.84, 0.16);
        }
        "Scanning" => {
            p.scan = 1.;
            p.head = -0.7 + 0.17 * (2. * t).sin();
            p.eye_x = -24.;
            p.eye_y = 21. * (3. * t).sin();
            p.paper = 0.98;
            p.tilt = 0.07 * (3. * t).sin();
            p.squint = 0.73;
            p.nod = 6. * (3. * t).sin();
        }
        "Calculating" => {
            p.head = -0.11;
            p.math = 1.;
            p.tilt = 0.045 * nod;
            p.antenna = 0.12 * (14. * t).sin();
            p.chin = 0.85;
            p.scratch = (8. * t).sin().max(0.);
        }
        "Waiting" => {
            p.tilt = 0.13 + 0.05 * (2. * t).sin();
            p.eye_y = -13.;
            if t < 15. {
                p.wave = 0.8 * beat(5., 5.64, 12.5, 13.3);
                p.wiggle = 0.45 * nod
            } else if t < 30. {
                p.wave = beat(15., 15.55, 29.3, 30.);
                p.wiggle = (18. * t).sin();
                p.lift = 58. * jump(t % 5., 0.92, 0.21)
            } else if t < 60. {
                let s = (t - 30.) % 15.;
                if s < 4.72 {
                    *p = target(3, s)
                }
            } else if t < 180. {
                p.inspect = beat(60., 60.6, 179., 180.);
                p.twist = 0.45 * (t * 13.).sin();
                p.squint = 0.55;
                p.eye_x = 21. * (t * 1.6).sin()
            } else {
                p.sad = 1.;
                p.bob = -17.;
                p.nod = 19.;
                p.eye_y = 24.;
                p.antenna = -0.48
            }
        }
        "Warning" => {
            p.wave = 0.87 + 0.1 * nod;
            p.raise = p.wave;
            p.shock = 0.76;
            p.wiggle = 0.32 * nod;
            p.head += 0.21 * (t * 3.).sin();
        }
        "Celebrating" => {
            let turn = TAU * ramp(t, 0.94, 2.36);
            p.base -= turn;
            p.body -= turn;
            p.head -= turn;
            p.fold = beat(0.56, 0.94, 2.36, 2.73);
            p.wave = 1. - p.fold;
            p.raise = p.wave;
            p.wiggle = 0.6 * (t * 16.).sin() * p.wave;
            p.smile = 1.;
            p.lift = 76. * jump(t, 0.45, 0.22) + 55. * jump(t, 2.85, 0.21);
            p.tilt = 0.14 * (6. * t).sin();
        }
        "Carrying" => {
            p.paper = 1.;
            p.eye_y = 22. * nod.max(0.);
            p.head = -0.17;
            p.tilt = 0.04;
            p.smile = 0.84;
        }
        "Presenting" => {
            p.projection = 1.;
            p.head = -0.7;
            p.eye_x = -23.;
            p.tilt = 0.02;
            p.point = 0.7 + 0.06 * (3. * t).sin();
            p.x = 189.;
        }
        "Pointing" => {
            p.point = 1.;
            p.eye_x = -34.;
            p.head = -0.82;
            p.lean = -0.08;
            p.nod = 6. * nod;
        }
        "Salute" => {
            p.salute = beat(0., 0.35, 1.42, 1.85);
            p.head = -0.06;
            p.tilt = 0.;
            p.nod = 16. * pulse(t, 0.87, 0.13);
            p.smile = ramp(t, 1.45, 1.85);
        }
        "Sleep" => {
            p.asleep = 1.;
            p.bob = -16. + 3. * (2. * t).sin();
            p.tilt = 0.28 + 0.035 * (2. * t).sin();
            p.nod = 24. + 4. * (2. * t).sin();
            p.antenna = -0.69 + 0.17 * pulse(t % 8., 5., 0.11);
            p.dream = beat(4., 5., 8., 9.) * 0.95;
            p.flap = (21. * t).sin();
            p.dangle = p.dream * 0.24;
        }
        "Peek" => {
            let hide = beat(0.08, 1.08, 2.99, 4.);
            p.x = (226. * 600. / 184. + 29.) * hide;
            p.head = -0.39 - 0.35 * hide;
            p.tilt = -0.24 * hide;
            p.lean = -0.18 * hide;
            p.eye_x = -29. * hide;
            p.wink = pulse(t, 2.33, 0.12);
        }
        "Catch" => {
            p.catch_sheet = beat(0., 0.05, 2.68, 2.8);
            p.paper = beat(0.2, 0.87, 2.15, 2.8);
            p.eye_y = -35. + 64. * ramp(t, 0.2, 0.9);
            p.eye_x = 32. * (1. - ramp(t, 0.2, 0.9));
            p.bob = -19. * pulse(t, 0.92, 0.11);
            p.smile = ramp(t, 0.99, 1.32);
            p.file = ramp(t, 2.14, 2.8);
        }
        "Wake" => {
            p.shock = 1. - ramp(t, 0.2, 0.6);
            p.smile = ramp(t, 0.69, 0.95);
            p.open *= 1. - 0.97 * pulse(t, 0.49, 0.08);
        }
        "Goodbye" => {
            p.wave = 1.;
            p.wiggle = (16. * t).sin();
            p.smile = 1.;
            p.tilt = -0.15;
        }
        "Fetch" | "Return" => {}
        "Knock" => {
            // Close to the glass, three raps, then a look around.
            let u = t % 3.2;
            for hit in [0.42, 0.74, 1.06] {
                p.tap += pulse(u, hit, 0.06);
            }
            let listen = beat(1.35, 1.7, 2.7, 3.1);
            p.z = 120.;
            p.head = -0.22 + 0.5 * listen;
            p.tilt = -0.1 + 0.22 * listen;
            p.eye_x = -20. + 44. * listen;
            p.eye_y = 6.;
            p.squint = 0.4 * listen;
            p.lean = -0.05 * (1. - listen);
            p.grip = 1.;
            p.tx = -150. - 14. * p.tap;
            p.ty = -322. + 26. * p.tap;
            p.angle = 2.7;
            p.nod += 5. * p.tap;
            p.antenna = 0.2 * p.tap;
        }
        "Sign" => {
            p.sign = ramp(t, 0.1, 0.5);
            p.paper = 1.;
            p.head = 0.12 * (t * 1.3).sin();
            p.tilt = 0.12 * (t * 1.3).sin();
            p.eye_x = 0.;
            p.eye_y = 0.;
            p.lift = 26. * jump(t % 4., 1., 0.2) + 26. * jump(t % 4., 1.5, 0.2);
            p.sad = 0.6;
        }
        "Funeral" => {
            p.grave = ramp(t, 0.1, 0.8);
            p.sad = ramp(t, 0.4, 1.);
            p.head = -0.62;
            p.eye_x = -24.;
            p.eye_y = 30.;
            p.x = 110.;
            p.nod = 18. + 3. * (t * 1.6).sin();
            p.bob = -9.;
            p.antenna = -0.5;
            p.open *= 1. - 0.8 * pulse(t % 3., 2., 0.3);
            p.fold = ramp(t, 0.5, 1.1);
        }
        "Hero" => {
            p.cape = ramp(t, 0., 0.45);
            p.raise = ramp(t, 0.35, 0.7);
            p.lift = ramp(t, 0.7, 1.4) * (46. + 9. * (t * 2.6).sin());
            p.head = 0.2;
            p.body = 0.16;
            p.tilt = -0.08 + 0.03 * nod;
            p.eye_x = 18.;
            p.eye_y = -16.;
            p.smile = ramp(t, 0.6, 1.);
            p.lean = 0.05;
        }
        "Slip" => {
            p.slip = ramp(t, 0.1, 0.42) - ramp(t, 2.2, 2.6);
            p.shock = p.slip;
            p.wave = beat(1.9, 2.2, 2.75, 3.1) * 0.6;
            p.raise = beat(1.8, 2.15, 2.75, 3.1);
            p.head = 0.;
            p.bob = -14. * pulse(t, 2.62, 0.09);
            p.eye_x = 30. * (t * 9.).sin() * p.slip - 34. * beat(2.8, 2.9, 3.1, 3.2);
            p.smile = ramp(t, 2.8, 3.);
            p.antenna = 0.5 * p.slip * (t * 14.).sin();
        }
        _ => work(p, name, t),
    }
}
fn work(p: &mut Pose, name: &str, t: f32) {
    p.head = -0.55;
    p.eye_x = -18.;
    p.eye_y = 24.;
    p.nod = 7.;
    p.tilt = -0.04;
    match name {
        "Mail" => {
            let caught = ramp(t, 0.18, 0.91);
            let open = ramp(t, 1.3, 1.92);
            let stow = ramp(t, 3.2, 3.85);
            p.paper = caught * (1. - stow);
            p.head = -0.86 + 0.74 * caught;
            p.eye_x = -36. * (1. - caught) + 14. * open * (6. * t).sin();
            p.eye_y = -31. + 60. * caught - 16. * open;
            p.nod = 9. * caught + 15. * pulse(t, 0.94, 0.13);
            p.shock = pulse(t, 0.32, 0.28);
            p.smile = ramp(t, 1.68, 2.1);
            p.wink = pulse(t, 2.9, 0.095);
            p.tilt = 0.18 * (1. - caught) - 0.11 * open;
            p.bob = -21. * pulse(t, 0.93, 0.125);
        }
        "Meeting" => {
            let ring = (23. * t).sin() * (ramp(t, 0.36, 0.71) - ramp(t, 2.5, 2.9));
            p.paper = ramp(t, 0.06, 0.47) - ramp(t, 3.47, 3.95);
            p.head = -0.09 + 0.1 * ring;
            p.eye_x = 0.;
            p.eye_y = 33. * (1. - ramp(t, 1.38, 1.62));
            p.tilt = 0.07 * ring + 0.15 * pulse(t, 2.77, 0.36);
            p.antenna = 0.32 * ring;
            p.shock = 0.8 * pulse(t, 0.74, 0.27);
            p.nod = 11. * (6. * t).sin();
            p.lift = 42. * jump(t, 1.82, 0.23);
            p.smile = ramp(t, 2.44, 2.73);
        }
        "Alarm" => {
            p.shock = 1.;
            p.head = -0.16 + 0.24 * (t * 5.).sin();
            p.eye_y = -7.;
            p.eye_x = 19. * (t * 5.).sin();
            p.wave = 0.95;
            p.raise = 0.95;
            p.wiggle = (18. * t).sin();
            p.antenna = 0.25 * (8. * t).sin();
            p.tilt = 0.12 * (10. * t).sin();
            p.lift = 69. * jump(t % 0.87, 0.43, 0.23);
            p.bob = -18. * pulse(t % 0.87, 0.17, 0.08);
        }
        "Coding" | "Terminal" | "Focus" => {
            p.body = -1.32;
            p.base = -1.31;
            p.x = 105.;
            p.head = -1.32;
            p.eye_x = -17. + 9. * (4. * t).sin();
            p.eye_y = 32.;
            p.nod = 11. + 3. * (7. * t).sin();
            p.typing = 1.;
            p.laptop = 1.;
            p.left = (t * 23.).sin().max(0.).powi(2);
            p.right = (-(t * 23.).sin()).max(0.).powi(2);
        }
        "Welding" | "Wiring" | "Building" | "Testing" | "Packing" => {
            let a = (t * 3.).sin();
            p.build_time = if name == "Building" { t } else { 0. };
            p.building = if name == "Building" { 1. } else { 0. };
            p.x = 90.;
            p.squint = if name == "Welding" { 0.65 } else { 0.17 };
            p.eye_x = -33.;
            p.nod = 13. + 4. * a;
            p.grip = 1.;
            p.tx = -249. + 21. * a;
            p.ty = -223. + 17. * (t * 3.).cos();
            p.angle = 0.54;
        }
        "Searching" => {
            p.head = -0.32 + 0.25 * (2. * t).sin();
            p.nod = 6. * (t * 3.).cos();
            p.eye_y = 0.;
            p.eye_x = 0.;
            p.binoculars = 1.;
            p.grip = 1.;
            p.tx = -157.;
            p.ty = -376.;
            p.angle = 2.38;
        }
        "Debugging" => {
            let v = t % 6.;
            let run = ramp(v, 1., 2.45);
            let back = ramp(v, 4.55, 5.86);
            let caught = ramp(v, 2.14, 2.93) - ramp(v, 3.04, 3.67);
            p.x = -170. * (run - back);
            p.lean = -0.08 * caught;
            p.eye_x = -32.;
            p.eye_y = 32.;
            p.squint = 0.48 * (1. - run);
            p.nod = 8. + 23. * caught;
            p.smile = ramp(v, 3.21, 3.7) - back;
            p.grip = 1. - back;
            p.tx = -215.;
            p.ty = -246. + 173. * caught;
            p.angle = 2.85 * (1. - run);
        }
        "Passed" => {
            p.applause = ramp(t, 0.56, 0.94);
            p.smile = ramp(t, 0.3, 0.85);
            p.head = -0.12;
            for hit in [1.21, 1.77, 2.31] {
                p.contact += pulse(t, hit, 0.128);
                p.bob -= 13. * pulse(t, hit, 0.1)
            }
        }
        "Failed" => {
            p.sad = ramp(t, 0.55, 1.2);
            p.shock = pulse(t, 0.4, 0.16);
            p.bob = -21. * pulse(t, 0.49, 0.21);
            p.tilt = 0.18 * p.sad;
            p.antenna = -0.4 * p.sad;
        }
        "Deploy" | "Report" => {
            p.head = -0.24 - 0.45 * ramp(t, 0., 1.6);
            p.eye_y = 33.;
            p.body = -0.08;
            p.wave = if name == "Deploy" {
                ramp(t, 1.42, 1.94)
            } else {
                0.
            };
            p.wiggle = (14. * t).sin();
            p.smile = 0.65;
            if name == "Report" {
                p.paper = ramp(t, 1.97, 2.55)
            }
        }
        "Monitoring" => {
            p.head = -0.38 + 0.29 * (t * 1.6).sin();
            p.eye_x = 24. * (t * 2.).sin();
            p.nod = 5. + 4. * (t * 2.7).sin();
        }
        "Package" | "Results" => {
            p.paper = 1.;
            p.head = -0.19;
            p.tilt = 0.08;
            p.nod = 8. * (t * 4.).sin();
            p.eye_y = 26. * (t * 4.).sin().max(0.);
        }
        "Brake" => {
            p.x = 90. * (PI * ramp(t, 0., 1.5)).sin();
            p.lean = 0.18 * pulse(t, 0.61, 0.18);
            p.shock = 1. - ramp(t, 0.6, 1.25);
            p.antenna = 0.36 * (18. * t).sin() * pulse(t, 0.8, 0.42);
        }
        "Phone" => {
            // Answer, listen, then nod twice in reply.
            let u = t % 3.6;
            let reply = pulse(u, 1.52, 0.15) + 0.75 * pulse(u, 1.92, 0.14);
            let listen =
                ramp(u, 0., 0.28) - ramp(u, 1.1, 1.45) + ramp(u, 2.42, 2.7) - ramp(u, 3.2, 3.6);
            p.phone = 1.;
            p.signal = listen * (0.6 + 0.4 * (t * 17.).sin());
            p.speaking = ramp(u, 0.92, 1.42) - ramp(u, 2.13, 2.61);
            p.body = -0.08 + 0.18 * p.speaking;
            p.tilt = 0.11 + 0.06 * listen - 0.12 * p.speaking - 0.045 * reply;
            p.head = -0.12 + 0.06 * (2.1 * t).sin() + 0.34 * p.speaking;
            p.nod = 11. * reply - 4. * listen;
            p.eye_x = -19. * listen + 7. * (5. * t).sin() + 21. * p.speaking;
            p.eye_y = -12. * listen + 18. * reply;
            p.antenna += 0.09 * reply;
            p.smile = 0.65 * reply;
        }
        "Farewell" => {
            p.wave = 1.;
            p.wiggle = (t * 14.).sin();
            p.eye_y = 0.;
            p.smile = 1.;
        }
        _ => {}
    }
}
#[test]
fn reaction_targets_match_original() {
    let checks: Vec<(String, f32, f32, Vec<f32>)> =
        serde_json::from_slice(include_bytes!("../assets/reactions.json")).unwrap();
    let mut seen = std::collections::HashSet::new();
    for (name, duration, t, expected) in checks {
        let mode = index(&name).unwrap();
        seen.insert(mode);
        assert_eq!(ACTIONS[mode].2, duration);
        let p = target(mode, t);
        if name == "Monitoring" {
            assert_eq!(p.sip, 0.);
            continue;
        }
        if matches!(name.as_str(), "Coding" | "Terminal") {
            assert!(p.head < -0.9 && p.x > 100. && p.laptop == 1.);
            continue;
        }
        let actual = [
            p.x,
            p.z,
            p.head,
            p.tilt,
            p.nod,
            p.eye_x,
            p.eye_y,
            p.open,
            p.lift,
            p.left,
            p.right,
            p.chin,
            p.wave,
            p.antenna,
            p.body,
            p.grip,
            p.tx,
            p.ty,
            p.contact,
            p.paper,
            p.applause,
            p.sip,
            p.shock,
            p.smile,
            p.sad,
            p.lean,
            p.bob,
            p.raise,
            p.squint,
            p.inspect,
            p.point,
            p.math,
            p.scan,
            p.fold,
            p.projection,
            p.show,
            p.squeeze,
            0.,
            p.wink,
            p.wiggle,
            p.asleep,
            p.dangle,
            p.salute,
            p.drive,
            p.focus,
            p.angle,
            p.file,
            p.catch_sheet,
        ];
        assert_eq!(actual.len(), expected.len());
        for (i, (a, b)) in actual.into_iter().zip(expected).enumerate() {
            assert!(
                (a - b).abs() < 0.003,
                "{name} t={t} joint {i} got {a} expected {b}"
            );
        }
    }
    assert_eq!(seen.len(), 41);
}
