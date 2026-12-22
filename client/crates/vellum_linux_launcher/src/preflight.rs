//! Collect every missing runtime and installation problem before starting a download.

use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

const REQUIRED_KIB: i64 = 250 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Missing {
    Devices,
    Audio,
    Graphics,
}

impl Missing {
    fn packages(&self) -> [&'static str; 3] {
        match self {
            Self::Devices => ["libudev1", "systemd-libs", "systemd-libs"],
            Self::Audio => ["libasound2", "alsa-lib", "alsa-lib"],
            Self::Graphics => ["libvulkan1", "vulkan-loader", "vulkan-icd-loader"],
        }
    }
}

#[derive(Debug)]
pub struct PreflightReport {
    pub missing: Vec<Missing>,
    pub directory_error: Option<String>,
}

impl PreflightReport {
    pub fn check(dir: &Path, available: impl Fn(&str) -> bool) -> Self {
        let mut missing = Vec::new();
        if !available("libudev.so.1") {
            missing.push(Missing::Devices);
        }
        if !available("libasound.so.2") {
            missing.push(Missing::Audio);
        }
        if !available("libvulkan.so.1") && !available("libGL.so.1") {
            missing.push(Missing::Graphics);
        }
        let directory_error = check_directory(dir)
            .err()
            .map(|error| format!("{}: {error}", dir.display()));
        Self {
            missing,
            directory_error,
        }
    }

    pub fn ready(&self) -> bool {
        self.missing.is_empty() && self.directory_error.is_none()
    }

    pub fn commands(&self) -> [String; 3] {
        let mut commands =
            ["sudo apt install", "sudo dnf install", "sudo pacman -S"].map(str::to_owned);
        for problem in &self.missing {
            for (command, package) in commands.iter_mut().zip(problem.packages()) {
                write!(command, " {package}").unwrap();
            }
        }
        // Debian and Ubuntu renamed ALSA during the transition to 64-bit time.
        if self.missing.contains(&Missing::Audio) {
            let modern = commands[0].replace("libasound2", "libasound2t64");
            commands[0] = format!("{modern} || {}", commands[0]);
        }
        commands
    }
}

impl fmt::Display for PreflightReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(error) = &self.directory_error {
            writeln!(f, "{error}")?;
        }
        if !self.missing.is_empty() {
            let [apt, dnf, pacman] = self.commands();
            writeln!(f, "Install the missing libraries and try again.")?;
            writeln!(f, "Debian / Ubuntu\n{apt}\nFedora\n{dnf}\nArch\n{pacman}")?;
        }
        Ok(())
    }
}

#[allow(unsafe_code)]
pub fn available(name: &str) -> bool {
    // SAFETY: The caller probes only the system libraries that the desktop host
    // loads at startup. No symbols or pointers outlive the library handle.
    unsafe { libloading::Library::new(name) }.is_ok()
}

fn check_directory(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    free_space(dir).map(|_| ())
}

fn free_space(dir: &Path) -> io::Result<i64> {
    let probe = dir.join(format!(".vellum-write-{}", std::process::id()));
    drop(fs::File::create_new(&probe)?);
    fs::remove_file(probe)?;

    // POSIX df reports blocks available to this user, excluding root's reserve.
    let output = Command::new("df")
        .env("LC_ALL", "C")
        .arg("-Pk")
        .arg(dir)
        .output()?;
    let kib = String::from_utf8_lossy(&output.stdout)
        .lines()
        .nth(1)
        .and_then(|line| line.split_whitespace().nth(3)?.parse::<i64>().ok())
        .filter(|_| output.status.success())
        .ok_or_else(|| io::Error::other("Could not determine free disk space."))?;
    if kib < REQUIRED_KIB {
        return Err(io::Error::other(
            "Vellum needs at least 250 MiB of free disk space.",
        ));
    }
    Ok(kib)
}

/// Probe the nearest existing parent while editing. Only Install creates folders.
#[cfg(target_os = "linux")]
pub fn location(home: &Path, text: &str) -> Result<(std::path::PathBuf, i64), String> {
    use std::path::Component;
    if text.chars().any(char::is_control) {
        return Err("Enter a folder on one line.".into());
    }
    let input = Path::new(text);
    let dir = input
        .strip_prefix("~")
        .map_or_else(|_| input.to_owned(), |rest| home.join(rest));
    if !dir.is_absolute() || dir.components().any(|c| c == Component::ParentDir) {
        return Err("Enter an absolute path or a path starting with ~/.".into());
    }
    let mut parent = dir.as_path();
    loop {
        match parent.symlink_metadata() {
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                parent = parent.parent().ok_or("No accessible parent folder.")?;
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    let real = parent.canonicalize().map_err(|e| e.to_string())?;
    if dir.starts_with(home) && !real.starts_with(home.canonicalize().map_err(|e| e.to_string())?) {
        return Err("Enter the full path to the folder outside your home directory.".into());
    }
    let kib = free_space(parent).map_err(|e| e.to_string())?;
    Ok((dir, kib))
}
