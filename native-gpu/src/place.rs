//! Finds the window an agent runs in. The hook looks up its parent processes and their console,
//! and the companion brings that window to the front. Only process ids and a window handle travel.
use std::collections::HashMap;
use windows::Win32::{
    Foundation::*,
    System::{
        Console::{AttachConsole, FreeConsole, GetConsoleWindow},
        Diagnostics::ToolHelp::*,
        Threading::*,
    },
    UI::WindowsAndMessaging::*,
};
type Processes = HashMap<u32, (u32, String)>;

unsafe fn processes() -> Processes {
    let mut list = Processes::new();
    let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
        return list;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
    while more {
        let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
        list.insert(
            entry.th32ProcessID,
            (
                entry.th32ParentProcessID,
                String::from_utf16_lossy(&entry.szExeFile[..len]).to_ascii_lowercase(),
            ),
        );
        more = Process32NextW(snapshot, &mut entry).is_ok();
    }
    let _ = CloseHandle(snapshot);
    list
}
unsafe fn born(pid: u32) -> Option<u64> {
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut times = [FILETIME::default(); 4];
    let [created, exited, kernel, user] = &mut times;
    let ok = GetProcessTimes(handle, created, exited, kernel, user);
    let _ = CloseHandle(handle);
    ok.ok()?;
    Some((times[0].dwHighDateTime as u64) << 32 | times[0].dwLowDateTime as u64)
}
/// The parents of a process, nearest first, up to the desktop. Windows reuses the ids of ended
/// processes, so a parent must be older than its child.
fn ancestors(list: &Processes, pid: u32, older: impl Fn(u32, u32) -> bool) -> Vec<u32> {
    let mut found = vec![];
    let mut child = pid;
    while let Some(&(parent, _)) = list.get(&child) {
        let Some((_, name)) = list.get(&parent) else {
            break;
        };
        if parent <= 4
            || found.len() == 12
            || found.contains(&parent)
            || matches!(
                name.as_str(),
                "explorer.exe" | "services.exe" | "svchost.exe"
            )
            || !older(parent, child)
        {
            break;
        }
        found.push(parent);
        child = parent;
    }
    found
}
/// The terminal window, if there is one, and the parent processes of this process.
pub fn locate() -> (i64, Vec<u32>) {
    unsafe {
        let pids = ancestors(&processes(), GetCurrentProcessId(), |parent, child| {
            born(parent).zip(born(child)).is_some_and(|(a, b)| a <= b)
        });
        let mut window = 0;
        for &pid in &pids {
            if AttachConsole(pid).is_err() {
                continue;
            }
            // Windows Terminal owns the hidden console window of each of its tabs.
            let root = GetAncestor(GetConsoleWindow(), GA_ROOTOWNER);
            if IsWindowVisible(root).as_bool() {
                window = root.0 as i64
            }
            let _ = FreeConsole();
            break;
        }
        (window, pids)
    }
}
unsafe extern "system" fn list(h: HWND, l: LPARAM) -> BOOL {
    let found = &mut *(l.0 as *mut Vec<(u32, HWND, String)>);
    if IsWindowVisible(h).as_bool()
        && GetWindow(h, GW_OWNER).is_err()
        && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
    {
        let mut title = [0u16; 512];
        let len = GetWindowTextW(h, &mut title);
        if len > 0 {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let title = String::from_utf16_lossy(&title[..len as usize]);
            found.push((pid, h, title.to_lowercase()))
        }
    }
    BOOL(1)
}
/// Takes the windows from front to back. An editor has one process for all its windows, so the
/// one that names the project wins.
fn choose<T: Copy>(windows: &[(u32, T, String)], pids: &[u32], project: &str) -> Option<T> {
    let project = project.to_lowercase();
    pids.iter().find_map(|pid| {
        let mut own = windows.iter().filter(|w| w.0 == *pid);
        let first = own.clone().next()?;
        let named = own.find(|w| !project.is_empty() && w.2.contains(&project));
        Some(named.unwrap_or(first).1)
    })
}
pub unsafe fn show(window: i64, pids: &[u32], project: &str) -> bool {
    let known = HWND(window as _);
    let target = if window != 0 && IsWindowVisible(known).as_bool() {
        known
    } else {
        let mut found: Vec<(u32, HWND, String)> = vec![];
        let _ = EnumWindows(Some(list), LPARAM(&mut found as *mut _ as isize));
        match choose(&found, pids, project) {
            Some(h) => h,
            None => return false,
        }
    };
    if IsIconic(target).as_bool() {
        let _ = ShowWindowAsync(target, SW_RESTORE);
    }
    SetForegroundWindow(target).as_bool()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walks_up_to_the_desktop() {
        let list: Processes = [
            (90, 80, "awesomo-native.exe"),
            (80, 70, "claude.exe"),
            (70, 60, "pwsh.exe"),
            (60, 50, "windowsterminal.exe"),
            (50, 4, "explorer.exe"),
        ]
        .map(|(pid, parent, name)| (pid, (parent, name.to_string())))
        .into();
        assert_eq!(ancestors(&list, 90, |_, _| true), [80, 70, 60]);
        assert_eq!(ancestors(&list, 90, |parent, _| parent != 70), [80]);
        assert!(ancestors(&list, 7, |_, _| true).is_empty());
    }
    #[test]
    fn prefers_the_project_window() {
        let windows = [
            (
                5,
                'a',
                "main.rs - swiftbox - visual studio code".to_string(),
            ),
            (5, 'b', "lib.rs - meritax - visual studio code".to_string()),
            (6, 'c', "meritax".to_string()),
        ];
        assert_eq!(choose(&windows, &[9, 5, 6], "Meritax"), Some('b'));
        assert_eq!(choose(&windows, &[5], "other"), Some('a'));
        assert_eq!(choose(&windows, &[5], ""), Some('a'));
        assert_eq!(choose(&windows, &[9], "meritax"), None);
    }
    #[test]
    fn locates_this_process() {
        let (_, pids) = locate();
        assert!(!pids.contains(&std::process::id()));
    }
}
