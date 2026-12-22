//! The player can install in an existing folder. Only remove files belonging
//! to the running copy, even if another installation now owns the launcher.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{Config, default_dir};
use vellum_update::Layout;
use vellum_update::host_replace::{HOST_VERSION, Kind, MARKER, RunningHost};

/// Remove the installed Linux game after shutdown. Keep the player's data.
///
/// # Errors
///
/// Returns an error if the host cannot identify or remove the installation.
pub fn uninstall(data: &Path) -> io::Result<()> {
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let config = default_dir(
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        Some(home.clone()),
    )
    .filter(|dir| dir.is_absolute())
    .ok_or_else(|| io::Error::other("No configuration directory."))?;
    remove(&env::current_exe()?, data, &config, &home, remove_package)
}

/// Only dpkg removes the root-owned launcher. Never pass the player's paths
/// to an elevated process. Ask before changing any files in the home folder.
fn remove_package() -> io::Result<()> {
    if !Path::new("/usr/bin/vellum").is_file() {
        return Ok(());
    }
    let owned = Command::new("/usr/bin/dpkg-query")
        .args(["--search", "/usr/bin/vellum"])
        .output()
        .is_ok_and(|output| output.status.success() && output.stdout.starts_with(b"vellum: "));
    if !owned {
        return Ok(());
    }
    let status = Command::new("/usr/bin/pkexec")
        .args(["/usr/bin/dpkg", "--remove", "vellum"])
        .status();
    if status.is_ok_and(|exit| exit.success()) {
        Ok(())
    } else {
        Err(io::Error::other(
            "The launcher was not removed. Run ‘sudo apt remove vellum’ and try again.",
        ))
    }
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

pub(crate) fn remove(
    exe: &Path,
    data: &Path,
    config: &Path,
    home: &Path,
    remove_launcher: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let dir = exe
        .parent()
        .ok_or_else(|| io::Error::other("Missing installation directory."))?;
    // An update can have moved the running executable aside for its successor.
    let host = dir.join("vellum_desktop");
    if (exe != host && exe != dir.join("vellum_desktop.old"))
        || RunningHost::locate(&host, Kind::LinuxExe).is_none()
    {
        return Err(io::Error::other("This is not an installed copy of Vellum."));
    }
    let layout = Layout::for_linux_host(data, &host);
    let canonical_host = host.canonicalize()?;
    let owns_launcher = Config::read(config, home)?
        .executable()
        .canonicalize()
        .is_ok_and(|path| path == canonical_host);
    if owns_launcher {
        remove_launcher()?;
    }

    // An unrelated file in the chosen folder or the update folder must survive.
    if layout
        .root()
        .symlink_metadata()
        .is_ok_and(|meta| meta.is_dir())
    {
        for path in [layout.versions(), layout.store(), layout.staging()] {
            if let Err(error) = fs::remove_dir_all(path)
                && error.kind() != io::ErrorKind::NotFound
            {
                return Err(error);
            }
        }
        for name in ["current.json", "current.lock", "launches.json", MARKER] {
            remove_file(&layout.root().join(name))?;
        }
        let _ = fs::remove_dir(layout.root());
    }
    if owns_launcher {
        remove_file(&config.join("launcher.json"))?;
        let _ = fs::remove_dir(config);
    }
    if let Some(base) = data.parent() {
        let entry = base.join("applications/com.playvellum.desktop");
        if fs::read_to_string(&entry)
            .is_ok_and(|text| text == vellum_update::paths::linux_menu_entry(&host))
        {
            remove_file(&entry)?;
            remove_file(&base.join("icons/hicolor/256x256/apps/com.playvellum.png"))?;
        }
    }
    remove_file(&dir.join("vellum_desktop.old"))?;
    remove_file(&dir.join("vellum_desktop.new"))?;
    remove_file(&host)?;
    remove_file(&dir.join(HOST_VERSION))?;
    let _ = fs::remove_dir(dir);
    Ok(())
}
