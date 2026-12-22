//! Keep the installer painting while the desktop's folder chooser is open.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use super::Location;

const TITLE: &str = "Choose install location";

pub(super) struct Picker(Child);

impl Picker {
    pub fn open(location: &Location) -> io::Result<Self> {
        let start = location.browse_from();
        let mut zenity = Command::new("zenity");
        zenity
            .args(["--file-selection", "--directory", "--title", TITLE])
            .arg("--filename")
            .arg(start.join(""));
        match zenity.stdout(Stdio::piped()).spawn() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Command::new("kdialog")
                .args(["--title", TITLE, "--getexistingdirectory"])
                .arg(start)
                .stdout(Stdio::piped())
                .spawn(),
            result => result,
        }
        .map(Self)
    }

    /// Both dialogs return one path on success and exit with 1 on Cancel.
    pub fn finished(&mut self, location: &mut Location) -> io::Result<bool> {
        let Some(status) = self.0.try_wait()? else {
            return Ok(false);
        };
        if status.success() {
            let mut path = String::new();
            self.0.stdout.take().unwrap().read_to_string(&mut path)?;
            let dir = Path::new(path.strip_suffix('\n').unwrap_or(&path));
            if !dir.is_absolute() {
                return Err(io::Error::other("No folder selected."));
            }
            location.choose(dir);
        } else if status.code() != Some(1) {
            return Err(io::Error::other("Could not open the folder chooser."));
        }
        Ok(true)
    }
}

#[cfg(test)]
impl Picker {
    // Supply a folder or a cancellation without opening a window.
    pub fn simulate(location: &mut Location, choice: Option<&Path>) {
        let mut command = if let Some(dir) = choice {
            let mut print = Command::new("printf");
            print.arg("%s\n").arg(dir);
            print
        } else {
            Command::new("false")
        };
        let mut picker = Self(command.stdout(Stdio::piped()).spawn().unwrap());
        picker.0.wait().unwrap();
        assert!(picker.finished(location).unwrap());
    }
}

impl Drop for Picker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
