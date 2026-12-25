//! Uninstalls the desktop app, from About or from `--uninstall`, which the Windows Apps list runs.
//! After a confirmed exit the host has released its own lock. Another profile can still be using
//! the same installation, and the Apps list can start this while the game is open.

use std::fs::{self, File, TryLockError};
use std::path::Path;

/// Error message returned when `--uninstall` is run while another Vellum instance holds a lock.
pub const RUNNING_ERROR: &str = "Quit Vellum before uninstalling.";

/// Prefix for uninstall failures so startup error formatting passes them through unchanged.
pub const ERROR_PREFIX: &str = "Vellum could not finish uninstalling:";

pub fn run(data_dir: &Path) -> Result<(), String> {
    ensure_not_running(data_dir)?;
    #[cfg(target_os = "macos")]
    {
        crate::macos_uninstall::run(data_dir.to_owned())
    }
    #[cfg(windows)]
    {
        crate::selfinstall::uninstall_running(data_dir)
            .map_err(|error| format!("{ERROR_PREFIX} {error}"))
    }
    #[cfg(target_os = "linux")]
    {
        vellum_linux_launcher::uninstall(data_dir)
            .map_err(|error| format!("{ERROR_PREFIX} {error}"))
    }
}

/// Refuses to uninstall if another Vellum process currently holds the `.lock` file in `data_dir`
/// or any named profile under `data_dir/profiles/`. Does not create any files or directories.
fn ensure_not_running(data_dir: &Path) -> Result<(), String> {
    check_lock_file(&data_dir.join(".lock"))?;
    let profiles = data_dir.join("profiles");
    if let Ok(entries) = fs::read_dir(&profiles) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                check_lock_file(&entry.path().join(".lock"))?;
            }
        }
    }
    Ok(())
}

fn check_lock_file(path: &Path) -> Result<(), String> {
    let Ok(file) = File::options().write(true).open(path) else {
        return Ok(());
    };
    match file.try_lock() {
        Err(TryLockError::WouldBlock) => Err(RUNNING_ERROR.to_owned()),
        Ok(()) | Err(TryLockError::Error(_)) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_not_running_detects_active_lock_without_creating_data_dir() {
        let scratch = crate::support::Scratch::new("uninstall-lock");
        let missing = scratch.path().join("never-created");
        ensure_not_running(&missing).unwrap();
        assert!(!missing.exists());

        // Default profile lock blocks uninstall.
        let held = crate::instance::lock(&missing).unwrap().unwrap();
        assert_eq!(ensure_not_running(&missing).unwrap_err(), RUNNING_ERROR);
        drop(held);
        ensure_not_running(&missing).unwrap();

        // Named profile lock also blocks uninstall.
        let profile_dir = missing.join("profiles/seat-1");
        fs::create_dir_all(&profile_dir).unwrap();
        let profile_lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(profile_dir.join(".lock"))
            .unwrap();
        profile_lock.try_lock().unwrap();
        assert_eq!(ensure_not_running(&missing).unwrap_err(), RUNNING_ERROR);
        drop(profile_lock);
        ensure_not_running(&missing).unwrap();
    }
}
