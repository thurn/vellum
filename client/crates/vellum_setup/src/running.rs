//! Whether Vellum is open, which an install and an uninstall both wait for.

use std::fs::{self, File, TryLockError};
use std::path::Path;

/// Whether a Vellum process holds the `.lock` file in `data_dir` or in any named profile under
/// `data_dir/profiles/`. Creates no file or folder.
#[must_use]
pub fn is_running(data_dir: &Path) -> bool {
    let held = |folder: &Path| {
        File::options()
            .write(true)
            .open(folder.join(".lock"))
            .is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
    };
    held(data_dir)
        || fs::read_dir(data_dir.join("profiles")).is_ok_and(|profiles| {
            profiles.flatten().any(|entry| {
                entry.file_type().is_ok_and(|kind| kind.is_dir()) && held(&entry.path())
            })
        })
}
