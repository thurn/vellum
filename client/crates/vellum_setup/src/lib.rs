//! `VellumSetup.exe`, the Windows installer, and what the Windows host shares with it: the window
//! it shows while the game downloads, and the uninstaller.
//!
//! Players download one published build of this program for good, so read `AGENTS.md` beside this
//! crate before you change it.
//!
//! `scene`, `art` and `canvas` are plain drawing code that every system's tests run. `window` owns
//! the Win32 window, `install` does the installer's work, and `system` writes the shortcut and the
//! registry entries and removes them.

#[cfg(any(windows, test))]
mod art;
#[cfg(any(windows, test))]
mod canvas;
#[cfg(windows)]
pub mod install;
#[cfg(test)]
mod manifest_tests;
pub mod running;
#[cfg(any(windows, test))]
mod scene;
#[cfg(windows)]
pub mod system;
#[cfg(test)]
mod tests;
#[cfg(windows)]
pub mod window;

use vellum_update::setup::Progress;
use vellum_update::{BootstrapError, BootstrapStage};

/// What the installer is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Connecting,
    /// Fetching the game files, with the share of them that has arrived.
    Downloading(f32),
    Installing,
    /// Everything is on disk and the game is opening its window.
    Starting,
}

impl Step {
    #[cfg(any(windows, test))]
    fn label(self) -> &'static str {
        match self {
            Self::Connecting => "Connecting",
            Self::Downloading(_) => "Downloading",
            Self::Installing => "Installing",
            Self::Starting => "Starting",
        }
    }

    /// The share of the bar that is full.
    #[cfg(any(windows, test))]
    fn fraction(self) -> f32 {
        match self {
            Self::Connecting => 0.0,
            Self::Downloading(share) => 0.96 * share.clamp(0.0, 1.0),
            Self::Installing => 0.98,
            Self::Starting => 1.0,
        }
    }
}

impl From<BootstrapStage> for Step {
    fn from(stage: BootstrapStage) -> Self {
        match stage {
            BootstrapStage::Checking => Self::Connecting,
            BootstrapStage::Downloading {
                downloaded_bytes,
                total_bytes,
                ..
            } => Self::Downloading(downloaded_bytes as f32 / total_bytes.max(1) as f32),
            BootstrapStage::Installing => Self::Installing,
        }
    }
}

/// The share of the bar that the host's download fills. The game is most of the rest.
const HOST_SHARE: f32 = 0.05;

impl From<Progress> for Step {
    fn from(progress: Progress) -> Self {
        match progress {
            Progress::Checking => Self::Connecting,
            Progress::Host {
                downloaded_bytes,
                total_bytes,
            } => {
                Self::Downloading(HOST_SHARE * downloaded_bytes as f32 / total_bytes.max(1) as f32)
            }
            Progress::Game(stage) => match stage.into() {
                Self::Downloading(share) => {
                    Self::Downloading(HOST_SHARE + (1.0 - HOST_SHARE) * share)
                }
                step => step,
            },
            Progress::Installing => Self::Installing,
        }
    }
}

/// Puts what the player can do about a failed download above the error itself.
#[must_use]
pub fn explain(error: BootstrapError) -> BootstrapError {
    match error {
        BootstrapError::Failed(why) => {
            // The errors of a request that got no answer start with its address.
            let advice = if why.starts_with("http") {
                "Check your internet connection."
            } else {
                "Vellum could not be downloaded."
            };
            BootstrapError::Failed(format!("{advice}\n{why}"))
        }
        BootstrapError::Cancelled => BootstrapError::Cancelled,
    }
}
