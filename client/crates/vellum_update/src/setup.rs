//! Installs Vellum from a signed release, for the installers a player downloads: `VellumSetup.exe`
//! (`vellum_setup`) and the Linux launcher (`vellum_linux_launcher`).
//!
//! A published installer is never rebuilt, so it carries no part of the app. It reads one manifest
//! ([`crate::manifest::setup_path`]) that names the newest host and the game that goes with it, of
//! any interface major, and installs both. A manifest with no `base` files installs only the host,
//! which then downloads the game itself: that is how a later release can change how the game is
//! stored without a new installer.
//!
//! Running an installer again repairs the app. Every file is checked and the damaged ones are
//! downloaded again, and what the launch guard recorded about earlier crashes is forgotten.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::atomic::write_atomic;
use crate::bootstrap::{BootstrapConfig, BootstrapError, BootstrapStage, Release};
use crate::fetch::Http;
use crate::host_replace::{HOST_VERSION, HostVersion, Kind, RunningHost, codesign_verify};

/// What an installer is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Fetching the signed manifest.
    Checking,
    /// Downloading the host.
    Host {
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    /// Downloading and assembling the game.
    Game(BootstrapStage),
    /// Putting the host in place.
    Installing,
}

/// Downloads the newest release for `config` and installs its host at `exe` and its game in
/// `config.layout`, and gives the release's serial. `config.interface_major` is not used.
/// `local_updates` tells the host to keep its updates beside the executable.
///
/// The host is put in place last, so that a failed first download leaves nothing that starts.
///
/// # Errors
///
/// [`BootstrapError::Cancelled`] when `cancel` becomes `true`, or [`BootstrapError::Failed`] when
/// the manifest or a file cannot be fetched or verified, or a file cannot be written.
pub fn install(
    config: &BootstrapConfig,
    exe: &Path,
    local_updates: bool,
    http: &dyn Http,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(Progress),
) -> Result<u64, BootstrapError> {
    let failed = |why: String| BootstrapError::Failed(why);
    report(Progress::Checking);
    let release = Release::fetch_setup(config, http, cancel)?;
    let manifest = release.manifest();
    let host = manifest
        .host
        .as_ref()
        .ok_or_else(|| failed("the release has no desktop host".to_owned()))?;
    if host.interface[0] != manifest.interface[0] {
        return Err(failed(
            "the desktop host and the game need different interfaces".to_owned(),
        ));
    }
    let target = RunningHost {
        kind: Kind::of_platform(&config.platform)
            .ok_or_else(|| failed(format!("{} has no desktop host", config.platform)))?,
        path: exe.to_path_buf(),
        exe: exe.to_path_buf(),
        seed_serial: 0,
    };
    let plan = target
        .plan(&manifest.files)
        .map_err(|why| failed(format!("invalid desktop host: {why:?}")))?;
    for planned in &plan {
        let total_bytes = planned.file.size;
        let mut progress = |downloaded_bytes| {
            report(Progress::Host {
                downloaded_bytes,
                total_bytes,
            });
        };
        progress(0);
        release.download(&planned.file.group, &planned.file.path, &mut progress)?;
    }
    if manifest.files.iter().any(|file| file.group == "base") {
        release.install_base(&mut |stage| report(Progress::Game(stage)))?;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(BootstrapError::Cancelled);
    }
    report(Progress::Installing);
    // Launches that crashed before this must not make the guard skip the version just installed.
    let _ = std::fs::remove_file(config.layout.launches_file());
    let version = HostVersion {
        commit: host.commit.clone(),
        serial: host.serial,
        local_updates,
    };
    let in_place = || -> std::io::Result<()> {
        if let Some(folder) = exe.parent() {
            std::fs::create_dir_all(folder)?;
            write_atomic(&folder.join(HOST_VERSION), &serde_json::to_vec(&version)?)?;
        }
        target.install(&config.layout, host, &plan, &codesign_verify)
    };
    in_place().map_err(|error| failed(format!("{}: {error}", exe.display())))?;
    Ok(manifest.serial)
}

/// Puts what the player can do about a failed download above the error itself. The advice names
/// the download page, because an installer is never rebuilt and may one day be too old to read a
/// release.
#[must_use]
pub fn explain(error: BootstrapError) -> BootstrapError {
    match error {
        BootstrapError::Failed(why) => {
            // The errors of a request start with its address. One that got an answer gives its
            // status.
            let advice = if why.starts_with("http") && !why.contains(": HTTP ") {
                "Check your internet connection."
            } else {
                "Try again, or get the latest installer at playvellum.com."
            };
            BootstrapError::Failed(format!("{advice}\n{why}"))
        }
        BootstrapError::Cancelled => BootstrapError::Cancelled,
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
