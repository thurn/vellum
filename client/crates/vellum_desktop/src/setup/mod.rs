//! The Windows installer's window: Vellum's purple cards over one progress bar, from the double
//! click on `VellumSetup.exe` until the game's own window is on screen. The installed host shows
//! the same window in the rare launch that finds no game files.
//!
//! `scene`, `art` and `canvas` are plain drawing code that every system's tests run. `window`
//! owns the Win32 window and `install` does the installer's work.

mod art;
mod canvas;
#[cfg(windows)]
pub mod install;
mod scene;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod window;

#[cfg(windows)]
pub use window::run;

use vellum_update::BootstrapStage;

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
    fn label(self) -> &'static str {
        match self {
            Self::Connecting => "Connecting",
            Self::Downloading(_) => "Downloading",
            Self::Installing => "Installing",
            Self::Starting => "Starting",
        }
    }

    /// The share of the bar that is full.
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
