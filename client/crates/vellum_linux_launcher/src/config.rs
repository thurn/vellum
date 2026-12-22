//! The launcher remembers the user's choice in the per-user configuration folder.

use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub install_dir: PathBuf,
}

pub fn default_dir(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    xdg.filter(|dir| dir.is_absolute())
        .or_else(|| home.map(|dir| dir.join(".config")))
        .map(|dir| dir.join("com.playvellum"))
}

impl Config {
    pub fn read(dir: &Path, home: &Path) -> io::Result<Self> {
        let config: Self = match fs::read(dir.join("launcher.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == ErrorKind::NotFound => Self {
                install_dir: home.join("Games/Vellum"),
            },
            Err(error) => return Err(error),
        };
        if !config.install_dir.is_absolute() {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "The install directory must be an absolute path.",
            ));
        }
        Ok(config)
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        vellum_update::write_atomic(&dir.join("launcher.json"), &serde_json::to_vec(self)?)
    }

    pub fn executable(&self) -> PathBuf {
        self.install_dir.join("vellum_desktop")
    }

    pub fn installed(&self) -> bool {
        self.executable()
            .symlink_metadata()
            .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
    }
}
