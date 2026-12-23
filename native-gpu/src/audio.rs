use std::{
    collections::VecDeque,
    f32::consts::TAU,
    sync::{
        mpsc::{sync_channel, Receiver, SyncSender},
        OnceLock,
    },
};
use windows::{
    core::PSTR,
    Win32::{Foundation::*, Media::Audio::*, System::Threading::*},
};
const RATE: usize = 48000;
#[derive(Clone, Copy, Debug)]
enum Voice {
    Metal,
    Motor,
    Beep,
    Boop,
}
use Voice::*;
#[derive(Default)]
struct Mix(VecDeque<f32>, #[cfg(test)] Vec<(String, [f32; 5])>);
impl Mix {
    fn tone(&mut self, voice: Voice, start: f32, end: f32, duration: f32, delay: f32, gain: f32) {
        #[cfg(test)]
        self.1.push((
            format!("{voice:?}").to_lowercase(),
            [start, end, duration, delay, gain],
        ));
        let sample = |s: f32| (s * RATE as f32).round() as usize;
        let offset = sample(delay + 0.006);
        let len = sample(duration + 0.006);
        if self.0.len() < offset + len {
            self.0.resize(offset + len, 0.);
        }
        // Web Audio biquad coefficients. Low-pass Q is expressed in dB.
        let metal = matches!(voice, Metal);
        let cutoff = match voice {
            Metal => start,
            Motor => 540.,
            _ => 1550.,
        };
        let (sin, cos) = (TAU * cutoff / RATE as f32).sin_cos();
        let alpha = sin / (2. * if metal { 3. } else { 10f32.powf(0.05) });
        let inv = 1. / (1. + alpha);
        let b0 = if metal { alpha } else { (1. - cos) * 0.5 } * inv;
        let b1 = if metal { 0. } else { 2. * b0 };
        let b2 = if metal { -b0 } else { b0 };
        let mut z1 = 0.;
        let mut z2 = 0.;
        let mut phase = 0f32;
        let mut noise = 0x5ea14613u32;
        for i in 0..len {
            let t = i as f32 / RATE as f32;
            let u = (t / duration).min(1.);
            let x = match voice {
                Metal => {
                    noise ^= noise << 13;
                    noise ^= noise >> 17;
                    noise ^= noise << 5;
                    noise as i32 as f32 / 2147483648.
                }
                Motor => 2. * ((phase + 0.5).fract() - 0.5),
                Beep => {
                    if phase < 0.5 {
                        1.
                    } else {
                        -1.
                    }
                }
                Boop => 1. - 4. * ((phase + 0.25).fract() - 0.5).abs(),
            };
            if !metal {
                phase = (phase + start * (end / start).powf(u) / RATE as f32).fract();
            }
            let y = b0 * x + z1;
            z1 = b1 * x + 2. * cos * inv * y + z2;
            z2 = b2 * x - (1. - alpha) * inv * y;
            let env = (t / 0.008).min(1.).min((1. - u) / 0.52);
            self.0[offset + i] += y * 0.0001 * (gain / 0.0001).powf(env);
        }
    }
    fn cue(&mut self, name: &str) {
        match name {
            "Mail" => {
                self.tone(Motor, 250., 96., 0.36, 0.72, 0.027);
                self.tone(Metal, 1600., 0., 0.08, 1.43, 0.08)
            }
            "Meeting" => {
                for t in [0.96, 1.16, 1.6, 1.8] {
                    self.tone(Boop, 1180., 1100., 0.22, t, 0.052)
                }
            }
            "Alarm" => {
                for t in [0.05, 0.58, 1.11] {
                    self.tone(Beep, 388., 675., 0.21, t, 0.038);
                    self.tone(Boop, 675., 340., 0.24, t + 0.21, 0.038)
                }
            }
            "Brake" | "Deploy" | "Report" | "Debugging" => {
                let (a, b, t, hz) = if name == "Deploy" {
                    (66., 218., 0.5, 1040.)
                } else {
                    (212., 54., 0.05, 700.)
                };
                self.tone(Motor, a, b, 0.52, t, 0.048);
                self.tone(Metal, hz, 0., 0.16, 0.51, 0.078)
            }
            "Typing" | "Coding" | "Packing" | "Testing" | "Building" | "Terminal" | "Wiring" => {
                self.tone(Motor, 93., 170., 0.28, 0.05, 0.028);
                for t in [0.34, 0.45, 0.69] {
                    self.tone(Metal, 1700. + 550. * t, 0., 0.041, t, 0.082)
                }
            }
            "Welding" | "Failed" => {
                for t in [0.64, 0.7, 0.84, 1.] {
                    self.tone(Metal, 2800., 0., 0.082, t, 0.085)
                }
            }
            "StepOdd" | "StepEven" => {
                let odd = name == "StepOdd";
                self.tone(Metal, if odd { 890. } else { 1130. }, 0., 0.048, 0., 0.072);
                self.tone(Boop, if odd { 152. } else { 170. }, 77., 0.052, 0., 0.043)
            }
            "Knock" => {
                for t in [0.98, 1.3, 1.62] {
                    self.tone(Boop, 190., 120., 0.07, t, 0.08)
                }
            }
            _ => {}
        }
        let notes: &[u16] = match name {
            "Mail" => &[525, 786],
            "Enable" => &[540, 800],
            "Land" => &[165, 112],
            "Contact" => &[240],
            "Attention" => &[692, 399, 813],
            "Waiting" => &[620, 370],
            "Brake" => &[240, 104],
            "Report" => &[410, 837],
            "Passed" => &[570, 890, 1140],
            "Failed" => &[405, 191, 126],
            "Results" => &[667, 431],
            "Searching" => &[800, 640],
            "Deploy" => &[519, 924],
            "Success" => &[697, 939, 1200],
            "Error" => &[300, 198],
            "Fetch" => &[240, 425],
            "Return" => &[425, 270],
            "Celebrating" => &[577, 769, 945, 1154],
            "Idea" => &[1100, 1320],
            "Warning" => &[380, 380],
            "Wake" => &[340, 668],
            "Sleep" => &[382, 232],
            "Typing" => &[168, 210, 157],
            "Catch" => &[320, 208],
            "Salute" => &[750, 891],
            "Funeral" => &[220, 220, 220, 175],
            "Hero" => &[523, 659, 784, 1046],
            "Slip" => &[880, 620, 410],
            "Sign" => &[620, 370],
            _ => &[],
        };
        for (i, &note) in notes.iter().enumerate() {
            let (v, bend, d) = if i % 2 == 0 {
                (Beep, 1.13, 0.085)
            } else {
                (Boop, 0.72, 0.14)
            };
            self.tone(
                v,
                note as f32,
                note as f32 * bend,
                d,
                i as f32 * 0.112,
                0.038,
            )
        }
        if notes.len() == 1 {
            self.tone(Metal, 1950., 0., 0.076, 0., 0.105)
        }
    }
}

// Queue short PCM blocks so new footsteps mix with sustained effects.
// The driver owns each header and its samples until unprepare succeeds.
#[derive(Default)]
struct Block {
    header: WAVEHDR,
    pcm: Vec<i16>,
}
unsafe fn stream(rx: &Receiver<&'static str>, mix: &mut Mix) -> bool {
    let Ok(event) = CreateEventW(None, false, false, None) else {
        return false;
    };
    let fmt = WAVEFORMATEX {
        wFormatTag: 1,
        nChannels: 1,
        nSamplesPerSec: RATE as u32,
        nAvgBytesPerSec: 2 * RATE as u32,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut device = HWAVEOUT::default();
    let size = std::mem::size_of::<WAVEHDR>() as u32;
    if waveOutOpen(
        Some(&mut device),
        WAVE_MAPPER,
        &fmt,
        event.0 as usize,
        0,
        CALLBACK_EVENT,
    ) != 0
    {
        let _ = CloseHandle(event);
        return false;
    }
    let mut blocks: VecDeque<*mut Block> = VecDeque::new();
    let mut ok = true;
    'play: loop {
        while let Ok(name) = rx.try_recv() {
            if name == "Mute" {
                mix.0.clear();
                break 'play;
            }
            mix.cue(name);
        }
        while blocks.len() < 3 && !mix.0.is_empty() {
            let mut b = Box::<Block>::default();
            b.pcm = mix
                .0
                .drain(..mix.0.len().min(RATE / 100))
                .map(|x| (x * 32767.) as i16)
                .collect();
            b.header.lpData = PSTR(b.pcm.as_mut_ptr().cast());
            b.header.dwBufferLength = (b.pcm.len() * 2) as u32;
            let ptr = Box::into_raw(b);
            if waveOutPrepareHeader(device, &raw mut (*ptr).header, size) != 0 {
                drop(Box::from_raw(ptr));
                ok = false;
                break 'play;
            }
            blocks.push_back(ptr);
            if waveOutWrite(device, &raw mut (*ptr).header, size) != 0 {
                ok = false;
                break 'play;
            }
        }
        let Some(&ptr) = blocks.front() else { break };
        match waveOutUnprepareHeader(device, &raw mut (*ptr).header, size) {
            0 => {
                blocks.pop_front();
                drop(Box::from_raw(ptr));
            }
            WAVERR_STILLPLAYING => {
                if WaitForSingleObject(event, 1000) != WAIT_OBJECT_0 {
                    ok = false;
                    break;
                }
            }
            _ => {
                ok = false;
                break;
            }
        }
    }
    if !blocks.is_empty() {
        waveOutReset(device);
        for ptr in blocks {
            if waveOutUnprepareHeader(device, &raw mut (*ptr).header, size) == 0 {
                drop(Box::from_raw(ptr))
            }
        }
    }
    if waveOutClose(device) == 0 {
        let _ = CloseHandle(event);
    }
    ok
}
pub fn play(name: &'static str) {
    static TX: OnceLock<SyncSender<&'static str>> = OnceLock::new();
    if !crate::desktop::audible() {
        if let Some(tx) = TX.get() {
            let _ = tx.try_send("Mute");
        }
        return;
    }
    let tx = TX.get_or_init(|| {
        let (tx, rx) = sync_channel(32);
        std::thread::spawn(move || {
            while let Ok(name) = rx.recv() {
                let mut mix = Mix::default();
                mix.cue(name);
                if !mix.0.is_empty() {
                    unsafe {
                        stream(&rx, &mut mix);
                    }
                }
            }
        });
        tx
    });
    let _ = tx.try_send(name);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_companion_score() {
        // Captured from companion.js by recording mechanism calls for each state.
        type Score = std::collections::BTreeMap<String, Vec<(String, f32, f32, f32, f32, f32)>>;
        let score: Score = serde_json::from_str(include_str!("audio.json")).unwrap();
        // The shows after Return are not in the original.
        assert_eq!(score.len(), crate::travel::RETURN);
        for action in &crate::ACTIONS[..=crate::travel::RETURN] {
            let name = action.0;
            let mut mix = Mix::default();
            mix.cue(name);
            if name == "Phone" {
                // Frequent tool calls should not ring repeatedly.
                assert!(mix.1.is_empty());
                continue;
            }
            let expected = &score[name];
            assert_eq!(mix.1.len(), expected.len(), "{name}");
            for ((voice, params), (kind, a, b, d, t, g)) in mix.1.iter().zip(expected) {
                assert_eq!(voice, kind, "{name}");
                for (x, y) in params.iter().zip([a, b, d, t, g]) {
                    assert!(
                        (x - y).abs() <= 0.000001 * y.abs().max(1.),
                        "{name} {voice} {x} != {y}"
                    );
                }
            }
        }
    }
    #[test]
    fn envelopes() {
        for (name, end_ms) in [
            ("Meeting", 2032),
            ("Alarm", 1572),
            ("Typing", 743),
            ("Mail", 1522),
            ("StepOdd", 64),
            ("Contact", 97),
            ("Deploy", 1032),
            ("Land", 264),
            ("Celebrating", 488),
        ] {
            let mut mix = Mix::default();
            mix.cue(name);
            assert_eq!(mix.0.len(), end_ms * 48, "{name}");
            assert!(mix.0.iter().all(|x| x.abs() < 0.3));
            assert!(mix.0.iter().any(|x| x.abs() > 0.01));
            assert!(mix.0.iter().take(288).all(|x| *x == 0.));
        }
        let mut mix = Mix::default();
        mix.cue("Idle");
        assert!(mix.0.is_empty());
        mix.cue("Meeting");
        mix.cue("StepEven");

        assert!(mix.0.iter().take(3000).any(|x| x.abs() > 0.01));
        assert!(mix.0.iter().skip(90000).any(|x| x.abs() > 0.01));
    }
    #[test]
    #[ignore = "requires a Windows playback device"]
    fn silent_output() {
        let (_tx, rx) = sync_channel(1);
        let mut mix = Mix::default();
        mix.0.resize(RATE / 8, 0.);
        assert!(unsafe { stream(&rx, &mut mix) });
        assert!(mix.0.is_empty());
    }
}
