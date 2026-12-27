//! Bounding the transcripts that cloud sessions send to the hub (`PUT /cloud/v1/transcript`),
//! one file per session in [`DIR`] beside the database.
//!
//! Nothing deleted them before: by December 27, 2026 they took 4.8 GiB of the hub's volume and
//! grew by about 1 GB a day. Their one reader, the repository's efficiency report, copies each
//! file into its own store soon after it changes, so an old file is only of use for reading a
//! session by hand. A session that sends its transcript again stores the whole of it again.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use ignite_core::time::Timestamp;
use ignite_store::{Result, StoreError};

/// The directory of the transcripts, beside the hub's database.
pub const DIR: &str = "cloud-transcripts";

/// A transcript last written longer ago than this many days is deleted.
pub const KEEP_DAYS: f64 = 7.0;

/// The most bytes of transcripts kept. Beyond it, those written longest ago are deleted.
pub const BUDGET_BYTES: u64 = 3 * 1024 * 1024 * 1024;

/// An upload that has written nothing for this long was abandoned, so its partial file is
/// deleted.
pub const PARTIAL_SECONDS: f64 = 3_600.0;

/// Deletes the transcripts in `dir` that are too old or over the budget, and abandoned uploads.
/// Returns the names of the files deleted.
pub fn tidy(dir: &Path, now: Timestamp) -> Result<Vec<String>> {
    tidy_to(dir, now, BUDGET_BYTES)
        .map_err(|e| StoreError::Invalid(format!("tidying the cloud transcripts: {e}")))
}

struct Stored {
    modified: Timestamp,
    bytes: u64,
    path: PathBuf,
}

fn tidy_to(dir: &Path, now: Timestamp, budget: u64) -> io::Result<Vec<String>> {
    let mut stored = files(dir)?;
    // Newest first, so the budget goes to the transcripts written last.
    stored.sort_by_key(|file| std::cmp::Reverse(file.modified));
    let mut kept = 0_u64;
    let mut deleted = Vec::new();
    for file in stored {
        let partial = file.path.extension().is_some_and(|e| e == "part");
        let keep_seconds = if partial {
            PARTIAL_SECONDS
        } else {
            KEEP_DAYS * 86_400.0
        };
        // A file over the budget still counts, so no older one is kept in its place.
        kept = kept.saturating_add(file.bytes);
        let over = !partial && kept > budget;
        if !over && now.seconds_since(file.modified) <= keep_seconds {
            continue;
        }
        match fs::remove_file(&file.path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => deleted.extend(
                file.path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned()),
            ),
        }
    }
    Ok(deleted)
}

/// The files in `dir`, or none when no cloud session has sent a transcript yet. A file that goes
/// while it is listed, as when an upload replaces it, is left out.
fn files(dir: &Path) -> io::Result<Vec<Stored>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let metadata = match entry.metadata() {
            Ok(metadata) if metadata.is_file() => metadata,
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let millis = metadata
            .modified()?
            .duration_since(UNIX_EPOCH)
            .map_or(0, |age| i64::try_from(age.as_millis()).unwrap_or(i64::MAX));
        found.push(Stored {
            modified: Timestamp::from_millis(millis),
            bytes: metadata.len(),
            path: entry.path(),
        });
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::time::Duration;

    use super::*;

    #[test]
    fn old_transcripts_those_over_the_budget_and_abandoned_uploads_are_deleted() {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("ignite-cloud-transcripts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let now = Timestamp::parse("2026-12-27T20:00:00Z").unwrap();
        assert_eq!(tidy(&dir, now).unwrap(), Vec::<String>::new());
        fs::create_dir_all(&dir).unwrap();
        for (name, hours) in [
            ("today.jsonl", 1),
            ("yesterday.jsonl", 24),
            ("this-week.jsonl", 6 * 24),
            ("last-week.jsonl", 8 * 24),
            ("sending.1.part", 0),
            ("abandoned.2.part", 2),
        ] {
            let path = dir.join(name);
            fs::write(&path, [b'x'; 100]).unwrap();
            let millis = now.plus_seconds(-3_600.0 * f64::from(hours)).millis();
            let at = UNIX_EPOCH + Duration::from_millis(u64::try_from(millis).unwrap());
            let file = File::options().write(true).open(&path).unwrap();
            file.set_modified(at).unwrap();
        }

        let deleted = tidy(&dir, now).unwrap();
        assert_eq!(deleted, ["abandoned.2.part", "last-week.jsonl"]);
        // The upload going on and the two newest transcripts fill the budget.
        assert_eq!(tidy_to(&dir, now, 300).unwrap(), ["this-week.jsonl"]);
        assert_eq!(tidy_to(&dir, now, 300).unwrap(), Vec::<String>::new());
        assert!(dir.join("sending.1.part").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
