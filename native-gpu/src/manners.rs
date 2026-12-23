//! Meeting manners: finds out if the user is in a call or gives a presentation.
use crate::hooks;
use windows::{
    core::w,
    Win32::UI::{
        Shell::{SHQueryUserNotificationState, QUNS_PRESENTATION_MODE},
        WindowsAndMessaging::FindWindowW,
    },
};
use windows_sys::Win32::{
    Foundation::ERROR_SUCCESS,
    System::Registry::{RegEnumKeyExW, RegGetValueW, HKEY_CURRENT_USER, *},
};

/// Windows keeps here which apps used the microphone and the camera, and when.
const STORE: &str =
    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
const SECOND: i64 = 10_000_000;
/// A voice command or a test recording is no call.
const START: i64 = 10 * SECOND;
/// Apps that crashed can stay in the list.
const END: i64 = 6 * 3600 * SECOND;
/// Some apps let go of the microphone when the user mutes it.
const PAUSE: u64 = 20_000;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn children(path: &str) -> Vec<String> {
    let mut names = vec![];
    unsafe {
        let mut key = std::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(path).as_ptr(),
            0,
            KEY_READ,
            &mut key,
        ) != ERROR_SUCCESS
        {
            return names;
        }
        let mut name = [0u16; 256];
        loop {
            let mut len = name.len() as u32;
            if RegEnumKeyExW(
                key,
                names.len() as u32,
                name.as_mut_ptr(),
                &mut len,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) != ERROR_SUCCESS
            {
                break;
            }
            names.push(String::from_utf16_lossy(&name[..len as usize]));
        }
        RegCloseKey(key);
    }
    names
}
fn time(path: &str, name: &str) -> Option<i64> {
    let mut value = 0i64;
    let mut size = 8;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(path).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_QWORD,
            std::ptr::null_mut(),
            (&mut value as *mut i64).cast(),
            &mut size,
        )
    };
    (code == ERROR_SUCCESS).then_some(value)
}
/// "C:#Program Files#Zoom#bin#Zoom.exe" or "MSTeams_8wekyb3d8bbwe".
fn label(key: &str) -> String {
    match key.rsplit_once('#') {
        Some((_, file)) => file.trim_end_matches(".exe").into(),
        None => key.split('_').next().unwrap_or(key).into(),
    }
}
/// The apps that listen or watch now, at a time in Windows file time.
fn listening(store: &str, now: i64) -> Vec<String> {
    let mut apps = vec![];
    for device in ["microphone", "webcam"] {
        let root = format!(r"{store}\{device}");
        let desktop = format!(r"{root}\NonPackaged");
        for parent in [root, desktop] {
            for key in children(&parent) {
                let path = format!(r"{parent}\{key}");
                let (Some(start), Some(0)) = (
                    time(&path, "LastUsedTimeStart"),
                    time(&path, "LastUsedTimeStop"),
                ) else {
                    continue;
                };
                let name = label(&key);
                if (START..END).contains(&(now - start)) && !apps.contains(&name) {
                    apps.push(name)
                }
            }
        }
    }
    apps
}
fn presenting() -> bool {
    unsafe {
        SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_PRESENTATION_MODE)
            // The slide show of PowerPoint.
            || FindWindowW(w!("screenClass"), None).is_ok()
    }
}
#[derive(Default)]
pub struct Watch {
    next: u64,
    heard: Option<u64>,
    pub apps: Vec<String>,
}
impl Watch {
    /// Looks every two seconds. True during a call or a presentation.
    pub fn poll(&mut self, now: u64, ignored: &[String]) -> bool {
        if now >= self.next {
            self.next = now + 2000;
            // From .NET ticks, since year 1, to file time, since 1601.
            self.apps = listening(STORE, hooks::utc() - 504_911_232_000_000_000);
            let call = self.apps.iter().any(|a| !ignored.contains(a));
            self.note(now, call || presenting())
        }
        self.heard.is_some()
    }
    fn note(&mut self, now: u64, active: bool) {
        if active {
            self.heard = Some(now)
        } else if self.heard.is_some_and(|at| now >= at + PAUSE) {
            self.heard = None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_who_is_listening() {
        let store = format!(r"Software\AwesomoTest{}", std::process::id());
        let now = 1000 * 3600 * SECOND;
        for (path, start, stop) in [
            (r"microphone\MSTeams_8wekyb3d8bbwe", now - 60 * SECOND, 0),
            (r"microphone\Old_x", now - 60 * SECOND, now - SECOND),
            (r"microphone\Dictation_x", now - 3 * SECOND, 0),
            (r"microphone\NonPackaged\C:#Apps#Crashed.exe", SECOND, 0),
            (r"webcam\NonPackaged\C:#Apps#Zoom.exe", now - 60 * SECOND, 0),
            (r"microphone\NonPackaged\D:#Zoom.exe", now - 60 * SECOND, 0),
        ] {
            for (name, value) in [("LastUsedTimeStart", start), ("LastUsedTimeStop", stop)] {
                let code = unsafe {
                    RegSetKeyValueW(
                        HKEY_CURRENT_USER,
                        wide(&format!(r"{store}\{path}")).as_ptr(),
                        wide(name).as_ptr(),
                        REG_QWORD,
                        (&value as *const i64).cast(),
                        8,
                    )
                };
                assert_eq!(code, ERROR_SUCCESS);
            }
        }
        let apps = listening(&store, now);
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(&store).as_ptr()) };
        assert_eq!(apps, ["MSTeams", "Zoom"]);
        assert!(listening(&store, now).is_empty());
    }
    #[test]
    fn a_short_silence_is_part_of_the_call() {
        let mut w = Watch::default();
        for (now, active, call) in [
            (0, false, false),
            (2000, true, true),
            (4000, false, true),
            (20_000, true, true),
            (39_000, false, true),
            (40_000, false, false),
        ] {
            w.note(now, active);
            assert_eq!(w.heard.is_some(), call, "{now}");
        }
    }
}
