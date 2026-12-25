//! Uninstalls the desktop app, from About or from `--uninstall`, which the Windows Apps list runs.
//! After a confirmed exit the host has released its own lock. Another profile can still be using
//! the same installation, and the Apps list can start this while the game is open.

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
        uninstall_running(data_dir).map_err(|error| format!("{ERROR_PREFIX} {error}"))
    }
    #[cfg(target_os = "linux")]
    {
        vellum_linux_launcher::uninstall(data_dir)
            .map_err(|error| format!("{ERROR_PREFIX} {error}"))
    }
}

/// Removes the installation this process belongs to.
#[cfg(windows)]
fn uninstall_running(data_dir: &Path) -> Result<(), String> {
    use vellum_setup::system;

    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let layout = vellum_update::Layout::running(data_dir);
    system::uninstall(&system::install_paths()?, layout.root(), Some(&exe))
}

/// Refuses to uninstall while any Vellum process uses `data_dir` or a named profile in it.
fn ensure_not_running(data_dir: &Path) -> Result<(), String> {
    if vellum_setup::running::is_running(data_dir) {
        Err(RUNNING_ERROR.to_owned())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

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
