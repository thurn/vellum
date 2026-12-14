//! Recovery mode marker (`recovery.json`) and in-progress game indicator in the app's data
//! folder.
//!
//! Before any recovery action (a client library reload after a panic, a frame-thread hang restart,
//! a repeated session panic, or a crash loop while a game was in progress), a [`RecoveryMarker`]
//! is written atomically to `<data_dir>/recovery.json`. Leaving recovery mode (`resume`,
//! `exit-recovery`, or starting a game) deletes the marker.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::atomic::write_atomic;

/// Name of the recovery marker file in the app's data folder.
pub const RECOVERY_FILE: &str = "recovery.json";

/// Name of the lightweight indicator file written while a live game is in progress so launch-time
/// guards (which do not link the rules engine) can tell whether an unclean exit happened during a
/// game.
pub const GAME_IN_PROGRESS_FILE: &str = "game-in-progress";

/// Reload reason sent on `VELLUM_REQUEST_RELOAD` when `with_client` catches a panic in the client
/// library.
pub const RELOAD_REASON_RECOVERY: &str = "recovery";

/// Why the client entered recovery mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RecoveryReason {
    /// A call into the client library panicked inside `with_client`.
    ClientFailed,
    /// The frame thread hung past the restart threshold.
    FrameHang,
    /// The last launch ended uncleanly within one minute while a game was in progress.
    CrashLoop,
    /// The session thread panicked twice at the same decision index in the same game.
    RepeatedPanic,
    /// The player or operator explicitly requested recovery mode (`--recovery`, `reload`,
    /// `restart`).
    Asked,
}

impl RecoveryReason {
    /// The canonical kebab-case identifier stored in `recovery.json` and passed across FFI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClientFailed => "client-failed",
            Self::FrameHang => "frame-hang",
            Self::CrashLoop => "crash-loop",
            Self::RepeatedPanic => "repeated-panic",
            Self::Asked => "asked",
        }
    }

    /// Parses a kebab-case recovery reason string. `"recovery"` maps to [`Self::ClientFailed`]
    /// because Tier 2 library reloads pass `"recovery"` as the reload reason.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "client-failed" | RELOAD_REASON_RECOVERY => Some(Self::ClientFailed),
            "frame-hang" => Some(Self::FrameHang),
            "crash-loop" => Some(Self::CrashLoop),
            "repeated-panic" => Some(Self::RepeatedPanic),
            "asked" => Some(Self::Asked),
            _ => None,
        }
    }
}

impl fmt::Display for RecoveryReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Contents of `<data_dir>/recovery.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryMarker {
    pub reason: RecoveryReason,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub at: String,
    #[serde(default)]
    pub version: String,
}

impl RecoveryMarker {
    /// Path to `recovery.json` inside `data_dir`.
    #[must_use]
    pub fn path(data_dir: &Path) -> PathBuf {
        data_dir.join(RECOVERY_FILE)
    }

    /// Builds a marker timestamped at the current UTC instant.
    #[must_use]
    pub fn new(
        reason: RecoveryReason,
        detail: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        Self {
            reason,
            detail: detail.into(),
            at: utc_now(),
            version: version.into(),
        }
    }

    /// Whether `recovery.json` exists in `data_dir`.
    #[must_use]
    pub fn exists(data_dir: &Path) -> bool {
        Self::path(data_dir).is_file()
    }

    /// Reads and parses `<data_dir>/recovery.json`, returning `None` if it is missing or invalid.
    #[must_use]
    pub fn read(data_dir: &Path) -> Option<Self> {
        let bytes = fs::read(Self::path(data_dir)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    /// Writes this marker atomically to `<data_dir>/recovery.json`.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the folder cannot be created or the file cannot be written.
    pub fn write(&self, data_dir: &Path) -> io::Result<()> {
        let text = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        write_atomic(&Self::path(data_dir), &text)
    }

    /// Removes `<data_dir>/recovery.json` if it exists.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if removing an existing marker fails.
    pub fn delete(data_dir: &Path) -> io::Result<()> {
        match fs::remove_file(Self::path(data_dir)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// Path to the in-progress game indicator file inside `data_dir`.
#[must_use]
pub fn game_in_progress_path(data_dir: &Path) -> PathBuf {
    data_dir.join(GAME_IN_PROGRESS_FILE)
}

/// Whether `data_dir` records that a live game was in progress.
#[must_use]
pub fn has_game_in_progress(data_dir: &Path) -> bool {
    game_in_progress_path(data_dir).is_file()
}

/// Records or clears whether a live game is currently in progress in `data_dir`.
pub fn set_game_in_progress(data_dir: &Path, active: bool) {
    let path = game_in_progress_path(data_dir);
    if active {
        let _ = write_atomic(&path, b"1\n");
    } else {
        let _ = fs::remove_file(&path);
    }
}

/// Current UTC time as an RFC 3339 timestamp (`YYYY-MM-DDTHH:MM:SSZ`).
fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
const fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_writes_reads_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!RecoveryMarker::exists(dir.path()));
        assert_eq!(RecoveryMarker::read(dir.path()), None);

        let marker = RecoveryMarker::new(
            RecoveryReason::RepeatedPanic,
            "panicked twice at decision 7",
            "abc1234",
        );
        marker.write(dir.path()).unwrap();
        assert!(RecoveryMarker::exists(dir.path()));

        let read = RecoveryMarker::read(dir.path()).expect("marker present");
        assert_eq!(read, marker);
        assert!(read.at.ends_with('Z'));

        RecoveryMarker::delete(dir.path()).unwrap();
        assert!(!RecoveryMarker::exists(dir.path()));
        // Deleting again is a no-op.
        RecoveryMarker::delete(dir.path()).unwrap();
    }

    #[test]
    fn reasons_round_trip_and_parse_recovery_alias() {
        for reason in [
            RecoveryReason::ClientFailed,
            RecoveryReason::FrameHang,
            RecoveryReason::CrashLoop,
            RecoveryReason::RepeatedPanic,
            RecoveryReason::Asked,
        ] {
            assert_eq!(RecoveryReason::parse(reason.as_str()), Some(reason));
        }
        assert_eq!(
            RecoveryReason::parse(RELOAD_REASON_RECOVERY),
            Some(RecoveryReason::ClientFailed)
        );
        assert_eq!(RecoveryReason::parse("unknown"), None);
    }

    #[test]
    fn game_in_progress_indicator_toggles() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!has_game_in_progress(dir.path()));
        set_game_in_progress(dir.path(), true);
        assert!(has_game_in_progress(dir.path()));
        set_game_in_progress(dir.path(), false);
        assert!(!has_game_in_progress(dir.path()));
    }
}
