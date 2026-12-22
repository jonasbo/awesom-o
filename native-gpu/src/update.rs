//! Installation and updates with Velopack. An exe that was not installed never updates itself.
//!
//! The installation is in %LOCALAPPDATA%\AwesomoApp, which updates replace and the uninstaller
//! deletes. Preferences are in %LOCALAPPDATA%\Awesomo3000 and must never move there.
use crate::{desktop, setup};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};
use velopack::{
    sources::{FileSource, GithubSource, NoneSource, UpdateSource},
    Error, UpdateCheck, UpdateManager, VelopackApp,
};

const REPOSITORY: &str = "https://github.com/jonasbo/awesom-o";
const INTERVAL: Duration = Duration::from_secs(4 * 60 * 60);
static RESTARTED: AtomicBool = AtomicBool::new(false);
static READY: Mutex<Option<String>> = Mutex::new(None);

/// Must run before the window opens. The installer and uninstaller start the exe for a moment,
/// and then this does not return.
pub fn begin() {
    VelopackApp::build()
        // Would also stop a companion that is already running. See `apply`.
        .set_auto_apply_on_startup(false)
        .on_restarted(|_| RESTARTED.store(true, Ordering::Relaxed))
        .on_before_uninstall_fast_callback(|_| {
            desktop::settings::forget_startup();
            for source in ["Codex", "Claude"] {
                let _ = setup::Settings::user(source).and_then(|s| s.forget());
            }
        })
        .run();
}

/// Starts installing an update that an earlier run downloaded. If true, this process must end,
/// and the new version starts with the same arguments. Only for the listening companion.
pub fn apply() -> bool {
    // Right after an update, a version that is still waiting has just failed to install.
    !RESTARTED.load(Ordering::Relaxed)
        && start(true, std::env::args().skip(1).collect()).unwrap_or(false)
}

/// Installs the downloaded update once this process has ended, and starts the companion again.
pub fn install() -> Result<(), String> {
    match start(false, vec![]) {
        Ok(true) => Ok(()),
        Ok(false) => Err("The downloaded update is gone. Restart AWESOM-O to retry.".into()),
        Err(e) => Err(e.to_string()),
    }
}

fn start(silent: bool, arguments: Vec<String>) -> Result<bool, Error> {
    let manager = UpdateManager::new(NoneSource {}, None, None)?;
    let Some(update) = manager.get_update_pending_restart() else {
        return Ok(false);
    };
    manager.wait_exit_then_apply_updates(update, silent, true, arguments)?;
    Ok(true)
}

/// The version that is downloaded and waits for a restart.
pub fn ready() -> Option<String> {
    READY.lock().unwrap().clone()
}

/// GitHub Releases, or the folder in `AWESOMO_UPDATES`, which the installer test uses.
fn source() -> Box<dyn UpdateSource> {
    match std::env::var_os("AWESOMO_UPDATES") {
        Some(folder) if !folder.is_empty() => Box::new(FileSource::new(PathBuf::from(folder))),
        _ => Box::new(GithubSource::new(REPOSITORY, None, false)),
    }
}

/// Downloads updates now and every few hours.
pub fn watch() {
    let Ok(manager) = UpdateManager::new_boxed(source(), None, None) else {
        return;
    };
    thread::spawn(move || loop {
        // Without a connection the next round tries again.
        if let Ok(UpdateCheck::UpdateAvailable(update)) = manager.check_for_updates() {
            if manager.download_updates(&update, None).is_ok() {
                *READY.lock().unwrap() = Some(update.TargetFullRelease.Version.clone());
            }
        }
        thread::sleep(INTERVAL);
    });
}
