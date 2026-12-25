//! The same controls drive pointer hit testing, keyboard actions and painting.

use std::path::{Path, PathBuf};

use vellum_update::setup::Progress;
use vellum_update::{BootstrapError, BootstrapStage};

use crate::preflight::{self, PreflightReport};

pub const WIDTH: u32 = 520;
pub const HEIGHT: u32 = 360;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Browse,
    Install,
    Retry,
    Proceed,
    Copy,
    Package(usize),
    Close,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Browse => "Browse",
            Self::Install => "Install",
            Self::Retry => "Retry",
            Self::Proceed => "Continue anyway",
            Self::Copy => "Copy",
            Self::Package(i) => ["Debian / Ubuntu", "Fedora", "Arch"][i],
            Self::Close => "Cancel",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Rect(pub u32, pub u32, pub u32, pub u32);

impl Rect {
    pub fn contains(self, (x, y): (u32, u32)) -> bool {
        (self.0..self.0 + self.2).contains(&x) && (self.1..self.1 + self.3).contains(&y)
    }
}

pub const FIELD: Rect = Rect(32, 162, 338, 44);

pub struct Location {
    home: PathBuf,
    pub text: String,
    pub cursor: usize,
    pub selected: bool,
    pub status: Result<(PathBuf, i64), String>,
}

impl Location {
    pub fn new(home: PathBuf, dir: &Path) -> Self {
        let text = dir.strip_prefix(&home).map_or_else(
            |_| dir.display().to_string(),
            |rest| format!("~/{}", rest.display()),
        );
        Self {
            status: preflight::location(&home, &text),
            home,
            cursor: text.len(),
            text,
            selected: false,
        }
    }

    pub fn browse_from(&self) -> &Path {
        self.status
            .as_ref()
            .ok()
            .and_then(|(dir, _)| dir.ancestors().find(|path| path.is_dir()))
            .unwrap_or(&self.home)
    }

    pub fn choose(&mut self, dir: &Path) {
        *self = Self::new(self.home.clone(), dir);
    }

    pub fn edit(&mut self, insert: &str, backspace: bool, delete: bool) {
        if self.selected {
            self.cursor = 0;
            self.text.clear();
            self.selected = false;
        } else if backspace {
            let end = self.cursor;
            self.left();
            self.text.drain(self.cursor..end);
        } else if delete && self.cursor < self.text.len() {
            self.text.remove(self.cursor);
        }
        self.text.insert_str(self.cursor, insert);
        self.cursor += insert.len();
        self.status = preflight::location(&self.home, &self.text);
    }

    pub fn left(&mut self) {
        self.selected = false;
        self.cursor = self.text[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i);
    }

    pub fn right(&mut self) {
        self.selected = false;
        if let Some(c) = self.text[self.cursor..].chars().next() {
            self.cursor += c.len_utf8();
        }
    }
}

pub enum Screen {
    Welcome(Location),
    Warning {
        location: Location,
        report: PreflightReport,
        package: usize,
    },
    Download(Progress),
    Error(String),
    Done,
    Cancelled,
}

impl Screen {
    pub fn buttons(&self) -> Vec<(Action, Rect)> {
        let cancel = (Action::Close, Rect(374, 288, 114, 42));
        match self {
            Self::Welcome(_) => vec![
                (Action::Browse, Rect(382, 162, 106, 44)),
                (Action::Close, Rect(246, 288, 110, 42)),
                (Action::Install, Rect(368, 288, 120, 42)),
            ],
            Self::Warning { .. } => vec![
                (Action::Package(0), Rect(32, 147, 152, 32)),
                (Action::Package(1), Rect(190, 147, 84, 32)),
                (Action::Package(2), Rect(280, 147, 76, 32)),
                (Action::Copy, Rect(398, 147, 90, 32)),
                (Action::Retry, Rect(188, 288, 106, 42)),
                (Action::Proceed, Rect(306, 288, 182, 42)),
            ],
            Self::Error(_) => vec![(Action::Copy, Rect(248, 288, 114, 42)), cancel],
            Self::Download(_) => vec![cancel],
            Self::Done | Self::Cancelled => vec![],
        }
    }

    pub fn hit(&self, point: (u32, u32)) -> Option<Action> {
        self.buttons()
            .into_iter()
            .find(|(_, rect)| rect.contains(point))
            .map(|(action, _)| action)
    }

    pub fn copy_text(&self) -> Option<String> {
        match self {
            Self::Warning {
                report, package, ..
            } => Some(report.commands()[*package].clone()),
            Self::Error(why) => Some(why.clone()),
            Self::Welcome(location) => Some(location.text.clone()),
            _ => None,
        }
    }

    /// Recheck the location even when the user accepts missing runtime libraries.
    pub fn check(&mut self, action: Action, available: impl Fn(&str) -> bool) -> Option<PathBuf> {
        let old = std::mem::replace(self, Self::Cancelled);
        let (mut location, package) = match old {
            Self::Welcome(location) => (location, 0),
            Self::Warning {
                location, package, ..
            } => (location, package),
            _ => {
                *self = old;
                return None;
            }
        };
        location.status = preflight::location(&location.home, &location.text);
        if let Ok((dir, _)) = &location.status {
            let report = PreflightReport::check(dir, available);
            if let Some(error) = report.directory_error {
                location.status = Err(error);
            } else if !report.missing.is_empty() && action != Action::Proceed {
                *self = Self::Warning {
                    location,
                    report,
                    package,
                };
                return None;
            } else {
                *self = Self::Download(Progress::Checking);
                return Some(dir.clone());
            }
        }
        *self = Self::Welcome(location);
        None
    }

    pub fn finish<R>(&mut self, result: &Result<R, BootstrapError>) {
        *self = match result {
            Ok(_) => Self::Done,
            Err(BootstrapError::Cancelled) => Self::Cancelled,
            Err(BootstrapError::Failed(why)) => Self::Error(why.clone()),
        };
    }
}

pub struct Status {
    pub stage: &'static str,
    pub text: String,
    pub fraction: Option<f32>,
}

impl Status {
    pub fn from(progress: &Progress) -> Self {
        let (stage, done, total) = match progress {
            Progress::Checking | Progress::Game(BootstrapStage::Checking) => {
                return Self {
                    stage: "Release manifest",
                    text: "Checking for updates...".into(),
                    fraction: None,
                };
            }
            Progress::Installing | Progress::Game(BootstrapStage::Installing) => {
                return Self {
                    stage: "Finishing setup",
                    text: "Installing Vellum...".into(),
                    fraction: None,
                };
            }
            Progress::Host {
                downloaded_bytes,
                total_bytes,
            } => ("Desktop application", *downloaded_bytes, *total_bytes),
            Progress::Game(BootstrapStage::Downloading {
                downloaded_bytes,
                total_bytes,
                ..
            }) => ("Game files", *downloaded_bytes, *total_bytes),
        };
        let mb = |n: u64| n as f64 / (1024.0 * 1024.0);
        Self {
            stage,
            text: if total == 0 {
                "Downloading Vellum...".into()
            } else {
                format!(
                    "Downloading Vellum... {:.1} / {:.1} MB",
                    mb(done),
                    mb(total)
                )
            },
            fraction: (total > 0).then(|| (done as f32 / total as f32).min(1.0)),
        }
    }
}
