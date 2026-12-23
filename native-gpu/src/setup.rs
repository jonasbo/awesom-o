use crate::{hooks, Fallible};
use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::null,
    time::{SystemTime, UNIX_EPOCH},
};

// Reject duplicate keys before a JSON merge can discard unrelated settings.
struct Unique;
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Check;
        impl<'de> Visitor<'de> for Check {
            type Value = Unique;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_bool<E>(self, _: bool) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_f64<E>(self, _: f64) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_i64<E>(self, _: i64) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_u64<E>(self, _: u64) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_str<E>(self, _: &str) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_unit<E>(self) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                while seq.next_element::<Unique>()?.is_some() {}
                Ok(Unique)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut keys = std::collections::HashSet::new();
                while let Some(k) = map.next_key::<String>()? {
                    if !keys.insert(k) {
                        return Err(A::Error::custom("Duplicate setting"));
                    }
                    map.next_value::<Unique>()?;
                }
                Ok(Unique)
            }
        }
        d.deserialize_any(Check)
    }
}
pub fn parse(bytes: &[u8]) -> Fallible<Value> {
    let bytes = bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes);
    serde_json::from_slice::<Unique>(bytes)?;
    let v: Value = serde_json::from_slice(bytes)?;
    if !v.is_object() {
        return Err("Expected a JSON object".into());
    }
    Ok(v)
}
pub struct Settings {
    pub source: String,
    pub path: PathBuf,
    exe: PathBuf,
}
impl Settings {
    pub fn user(source: &str) -> Fallible<Self> {
        let (var, folder, file) = match source {
            "Codex" => ("CODEX_HOME", ".codex", "hooks.json"),
            "Claude" => ("CLAUDE_CONFIG_DIR", ".claude", "settings.json"),
            _ => return Err("Expected Codex or Claude".into()),
        };
        let base = match env::var_os(var).filter(|s| !s.to_string_lossy().trim().is_empty()) {
            Some(p) => PathBuf::from(p),
            None => PathBuf::from(env::var_os("USERPROFILE").ok_or("Missing user profile")?)
                .join(folder),
        };
        if !base.is_absolute() {
            return Err("Use an absolute agent configuration directory".into());
        }
        Ok(Self {
            source: source.into(),
            path: base.join(file),
            exe: env::current_exe()?,
        })
    }
    fn command(&self, kind: &str) -> Fallible<Value> {
        let path = self
            .exe
            .to_str()
            .ok_or("Invalid executable path")?
            .trim_start_matches(r"\\?\");
        let mut h = json!({"type":"command","timeout":2});
        if self.source == "Codex" {
            let path = path.replace('\\', "/");
            if !regex::Regex::new(r"^[A-Za-z]:/[\w./ ()-]+$")?.is_match(&path) {
                return Err("Use a local folder with a simple name for Codex hooks".into());
            }
            let exe = if path.contains([' ', '(', ')']) {
                format!("\"{path}\"")
            } else {
                path
            };
            h["command"] = json!(format!("{exe} --hook Codex"));
        } else {
            h["command"] = json!(path);
            h["args"] = json!(["--hook", "Claude"])
        }
        if kind != "SessionEnd" {
            h["async"] = json!(true)
        }
        Ok(h)
    }
    fn owned(&self, h: &Value) -> Option<bool> {
        if h["type"] != "command" {
            return None;
        }
        let command = h["command"].as_str()?;
        let (path, rust) = if self.source == "Codex" {
            if let Some(p) = command.strip_suffix(" --hook Codex") {
                (p, true)
            } else {
                (command.strip_suffix(" Codex")?, false)
            }
        } else if h["args"] == json!(["--hook", "Claude"]) {
            (command, true)
        } else if h["args"] == json!(["Claude"]) {
            (command, false)
        } else {
            return None;
        };
        let path = path
            .strip_prefix('"')
            .and_then(|p| p.strip_suffix('"'))
            .unwrap_or(path);
        if path.contains(['"', '\r', '\n', '|', '&', ';', '>', '<', '\x60']) {
            return None;
        }
        let exe = Path::new(path);
        if !exe.is_absolute() {
            return None;
        }
        let name = exe.file_name()?.to_str()?.to_ascii_lowercase();
        if rust
            && (matches!(name.as_str(), "awesomo-native.exe" | "awesomo-gpu.exe")
                || exe == self.exe)
        {
            Some(true)
        } else if !rust && name == "awesomohook.exe" {
            Some(false)
        } else {
            None
        }
    }
    fn load(&self) -> Fallible<(Option<Vec<u8>>, Value)> {
        let data = match fs::read(&self.path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((None, json!({}))),
            Err(e) => return Err(e.into()),
        };
        let doc = parse(&data)?;
        if !doc["hooks"].is_null() && !doc["hooks"].is_object() {
            return Err("Expected a hooks object".into());
        }
        for kind in hooks::events(&self.source) {
            let groups = &doc["hooks"][kind];
            if groups.is_null() {
                continue;
            }
            for g in groups.as_array().ok_or("Invalid event group")? {
                if !g["hooks"].is_array() {
                    return Err("Unrecognized hook group".into());
                }
            }
        }
        Ok((Some(data), doc))
    }
    pub fn status(&self) -> Fallible<&'static str> {
        let (_, doc) = self.load()?;
        let mut native = 0;
        let mut legacy = 0;
        let mut exact = 0;
        let events = hooks::events(&self.source);
        for kind in &events {
            let mut found = false;
            for g in doc["hooks"][*kind].as_array().into_iter().flatten() {
                for h in g["hooks"].as_array().into_iter().flatten() {
                    match self.owned(h) {
                        Some(true) => {
                            native += 1;
                            if g == &json!({"hooks":[self.command(kind)?]}) {
                                found = true
                            }
                        }
                        Some(false) => legacy += 1,
                        None => {}
                    }
                }
            }
            if found {
                exact += 1
            }
        }
        Ok(if native == 0 && legacy == 0 {
            "Off"
        } else if native == 0 {
            "C# hooks"
        } else if native == events.len() && exact == native && legacy == 0 {
            "Installed"
        } else {
            "Needs update"
        })
    }
    pub fn change(&self, enable: bool) -> Fallible<()> {
        // Removal is scoped to the Rust helper. Connect can migrate legacy commands.
        self.edit(
            enable,
            |h| matches!(self.owned(h), Some(native) if native || enable),
        )
    }
    fn status_command(&self) -> Fallible<String> {
        let path = self
            .exe
            .to_str()
            .ok_or("Invalid executable path")?
            .trim_start_matches(r"\\?\")
            .replace('\\', "/");
        // Claude Code runs this in Git Bash or PowerShell, which quote in different ways.
        if !regex::Regex::new(r"^[A-Za-z]:/[\w./-]+$")?.is_match(&path) {
            return Err("Claude limits need AWESOM-O in a folder without spaces".into());
        }
        Ok(format!("{path} --statusline"))
    }
    /// Whether Claude Code reports its limits to this executable.
    pub fn reads_limits(&self) -> bool {
        self.load()
            .ok()
            .zip(self.status_command().ok())
            .is_some_and(|((_, doc), own)| doc["statusLine"]["command"] == json!(own))
    }
    /// Adds or removes the status line. One that the user made stays.
    pub fn read_limits(&self, enable: bool) -> Fallible<()> {
        let (original, mut doc) = self.load()?;
        let ours = doc["statusLine"]["command"]
            .as_str()
            .is_some_and(|c| c.contains("awesomo-") && c.ends_with(" --statusline"));
        if enable {
            let command = self.status_command()?;
            if !doc["statusLine"].is_null() && !ours {
                return Err(format!(
                    "You already have a Claude Code status line, and AWESOM-O left it alone. To move his gauge, let your script pass its input to:\n\n{command}"
                )
                .into());
            }
            doc["statusLine"] = json!({"type":"command","command":command});
        } else if ours {
            doc.as_object_mut().unwrap().remove("statusLine");
        } else {
            return Ok(());
        }
        let mut bytes = serde_json::to_vec_pretty(&doc)?;
        bytes.push(b'\n');
        if original.as_deref() == Some(&bytes) {
            return Ok(());
        }
        replace(&self.path, original.as_deref(), &bytes)
    }
    /// Removes the hooks that run this very executable, for the uninstaller. Those of another
    /// copy stay.
    pub fn forget(&self) -> Fallible<()> {
        if self.source == "Claude" && self.reads_limits() {
            self.read_limits(false)?
        }
        let own = self.command("")?["command"].clone();
        let own = own.as_str().unwrap_or_default();
        self.edit(false, |h| {
            self.owned(h) == Some(true)
                && h["command"]
                    .as_str()
                    .is_some_and(|c| c.eq_ignore_ascii_case(own))
        })
    }
    fn edit(&self, enable: bool, unwanted: impl Fn(&Value) -> bool) -> Fallible<()> {
        let (original, mut doc) = self.load()?;
        if enable && !self.exe.is_file() {
            return Err("The companion executable is missing".into());
        }
        if !enable && doc["hooks"].is_null() {
            return Ok(());
        }
        let before = doc.clone();
        if doc["hooks"].is_null() {
            doc["hooks"] = json!({})
        }
        let map = doc["hooks"].as_object_mut().unwrap();
        let mut changed = false;
        for kind in hooks::events(&self.source) {
            let mut groups = map
                .get(kind)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut removed = false;
            groups.retain_mut(|g| {
                let list = g["hooks"].as_array_mut().unwrap();
                let n = list.len();
                list.retain(|h| !unwanted(h));
                removed |= n != list.len();
                n == 0 || !list.is_empty()
            });
            if enable {
                groups.push(json!({"hooks":[self.command(kind)?]}))
            }
            if enable || removed {
                changed = true;
                if groups.is_empty() {
                    map.remove(kind);
                } else {
                    map.insert(kind.into(), Value::Array(groups));
                }
            }
        }
        if !changed {
            return Ok(());
        }
        if map.is_empty() {
            doc.as_object_mut().unwrap().remove("hooks");
        }
        if doc == before {
            return Ok(());
        }
        let mut bytes = serde_json::to_vec_pretty(&doc)?;
        bytes.push(b'\n');
        replace(&self.path, original.as_deref(), &bytes)
    }
}
fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
fn replace(path: &Path, original: Option<&[u8]>, bytes: &[u8]) -> Fallible<()> {
    use windows_sys::Win32::Storage::FileSystem::{MoveFileW, ReplaceFileW};
    let dir = path.parent().ok_or("Missing configuration directory")?;
    fs::create_dir_all(dir)?;
    let stem = format!(
        "{}.{}-{}",
        path.file_name().unwrap().to_string_lossy(),
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    );
    let temp = dir.join(format!("{stem}.tmp"));
    let backup = dir.join(format!("{stem}.awesomo.bak"));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let update = (|| -> Fallible<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        let ok = if let Some(old) = original {
            if fs::symlink_metadata(path)?.file_type().is_symlink() {
                return Err("Refusing to replace a symlink".into());
            }
            if fs::read(path)? != old {
                return Err("Settings changed while editing. Retry.".into());
            }
            unsafe {
                ReplaceFileW(
                    wide(path).as_ptr(),
                    wide(&temp).as_ptr(),
                    wide(&backup).as_ptr(),
                    0,
                    null(),
                    null(),
                )
            }
        } else {
            unsafe { MoveFileW(wide(&temp).as_ptr(), wide(path).as_ptr()) }
        };
        if ok == 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(())
    })();
    if update.is_err() {
        let _ = fs::remove_file(temp);
    }
    update
}
pub fn cli(source: &str, action: &str) -> Fallible<String> {
    let settings = Settings::user(source)?;
    match action {
        "status" => {}
        "connect" => settings.change(true)?,
        "remove" => settings.change(false)?,
        _ => return Err("Expected status, connect or remove".into()),
    }
    Ok(format!(
        "{}   {}   {}",
        source,
        settings.status()?,
        settings.path.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_line_respects_yours() -> Fallible<()> {
        let dir = env::temp_dir().join(format!("awesomo-line-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let mut s = Settings {
            path: dir.join("settings.json"),
            exe: PathBuf::from(r"C:\Apps\awesomo-native.exe"),
            source: "Claude".into(),
        };
        fs::write(&s.path, r#"{"model":"opus"}"#)?;
        s.read_limits(true)?;
        assert!(s.reads_limits());
        assert_eq!(
            s.load()?.1["statusLine"]["command"],
            "C:/Apps/awesomo-native.exe --statusline"
        );
        s.forget()?;
        assert_eq!(s.load()?.1, json!({"model":"opus"}));
        let yours = r#"{"statusLine":{"type":"command","command":"mine.sh"}}"#;
        fs::write(&s.path, yours)?;
        assert!(s.read_limits(true).is_err());
        s.read_limits(false)?;
        assert_eq!(fs::read_to_string(&s.path)?, yours);
        fs::write(&s.path, "{}")?;
        s.exe = PathBuf::from(r"C:\My Apps\awesomo-native.exe");
        assert!(s.read_limits(true).is_err());
        fs::remove_dir_all(dir)?;
        Ok(())
    }
    #[test]
    fn safe_install_remove() -> Fallible<()> {
        let dir = env::current_dir()?.join("target").join(format!(
            "awesomo setup {}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        fs::create_dir(&dir)?;
        let exe = dir.join("awesomo-native.exe");
        fs::write(&exe, b"test")?;
        for agent in ["Claude", "Codex"] {
            let s = Settings {
                path: dir.join(format!("{agent}.json")),
                exe: exe.clone(),
                source: agent.into(),
            };
            let doc = json!({"unrelated":true,"hooks":{"Stop":[{"hooks":[{"type":"command","command":"unrelated.exe"}]}]}});
            fs::write(&s.path, doc.to_string())?;
            assert_eq!(s.status()?, "Off");
            s.change(true)?;
            assert_eq!(s.status()?, "Installed");
            let once = fs::read(&s.path)?;
            s.change(true)?;
            assert_eq!(once, fs::read(&s.path)?);
            let other = Settings {
                path: s.path.clone(),
                exe: dir.join("other").join("awesomo-native.exe"),
                source: agent.into(),
            };
            other.forget()?;
            assert_eq!(once, fs::read(&s.path)?);
            s.forget()?;
            assert_eq!(s.load()?.1, doc);
            s.change(true)?;
            s.change(false)?;
            assert_eq!(s.load()?.1, doc);
            for invalid in [
                r#"{"a":{"b":1,"b":2}}"#,
                "bad",
                r#"{"hooks":{"Stop":true}}"#,
            ] {
                fs::write(&s.path, invalid)?;
                assert!(s.change(true).is_err());
                assert_eq!(fs::read(&s.path)?, invalid.as_bytes());
            }
            fs::write(&s.path, b"{}")?;
            assert!(replace(&s.path, Some(b"stale"), b"new").is_err());
            assert_eq!(fs::read(&s.path)?, b"{}");
        }
        assert_eq!(
            fs::read_dir(&dir)?
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|s| s == "bak"))
                .count(),
            8
        );
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
