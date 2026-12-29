//! The modification times an unpacked cloud build pack and the checkout's files get, from which
//! Cargo decides what to rebuild.
//!
//! Cargo takes a unit as fresh when no file it read is newer than the unit's own record. A pack's
//! outputs carry the times of the machine that built them, so a file edited here must end up
//! newer than all of them. That does not follow from touching it: the other machine's clock can
//! be ahead, and a folder can be unpacked long after the touch. A landing that took a nearer pack
//! once failed with errors about code its branch had already changed, until the worker touched
//! the files by hand. So:
//!
//! - No unpacked output, and no time restored from the pack, is later than [`ceiling`], a moment
//!   before the edited files are touched. A later time is lowered rather than the edited files
//!   given a time in the future, because an edit made after that would then look older.
//! - A file written while the unpack was reading what git says is touched like an edited one.
//! - A folder that arrives later has the edited files touched again if it holds anything as new.
//! - A target directory that the pack does not replace is made older than the files whose times
//!   move back ([`age_kept`]).

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ignite_core::ids::Commit;
use ignite_git::{changed, refs, tracked};

use super::Manifest;
use crate::trees::seed::set_modified;

/// The time a path of the checkout gets.
pub(super) struct Entry {
    /// Relative to the checkout, the root being the empty path.
    path: String,
    /// The pack's recorded time, or `None` for the present time.
    pub time: Option<SystemTime>,
    /// The path's own time before anything was asked of git.
    read: SystemTime,
}

/// The latest time an unpacked output may carry: a second ago, so that a file touched from now on
/// is newer even on a volume that keeps whole seconds.
pub(super) fn ceiling() -> SystemTime {
    SystemTime::now() - Duration::from_secs(1)
}

/// Lowers the time of each file under `dir` that is later than `ceiling` to it, which keeps the
/// files' order. Returns the latest time a file is left with.
pub(super) fn cap(dir: &Path, ceiling: SystemTime) -> Result<SystemTime, String> {
    let failed = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
    let mut newest = UNIX_EPOCH;
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| failed(&dir, e))? {
            let entry = entry.map_err(|e| failed(&dir, e))?;
            let path = entry.path();
            let meta = entry.metadata().map_err(|e| failed(&path, e))?;
            if meta.is_dir() {
                dirs.push(path);
            } else if meta.is_file() {
                let mut time = meta.modified().map_err(|e| failed(&path, e))?;
                if time > ceiling {
                    time = ceiling;
                    set_modified(&path, time).map_err(|e| failed(&path, e))?;
                }
                newest = newest.max(time);
            }
        }
    }
    Ok(newest)
}

/// Makes the target directory `dir`, which the pack does not replace, older than every path that
/// is about to take an earlier time than it has. Such a path was written here since `dir`'s units
/// may have read it, and with its earlier time they would pass for fresh.
pub(super) fn age_kept(dir: &Path, times: &[Entry]) -> Result<(), String> {
    let oldest = times
        .iter()
        .filter_map(|entry| entry.time.filter(|time| *time < entry.read))
        .min();
    if let Some(oldest) = oldest
        && dir.is_dir()
    {
        cap(dir, oldest - Duration::from_secs(1))?;
    }
    Ok(())
}

/// Gives each path of `times` its time. One written since its own time was read is touched, except
/// a directory above one of `replaced`, the target directories just swapped, which that changed.
pub(super) fn apply(checkout: &Path, times: &[Entry], replaced: &[String]) -> Result<(), String> {
    let mut holders = HashSet::from([""]);
    for dir in replaced {
        let mut dir = parent(dir);
        while !dir.is_empty() {
            holders.insert(dir);
            dir = parent(dir);
        }
    }
    let now = SystemTime::now();
    for entry in times {
        let path = checkout.join(&entry.path);
        let Some(current) = modified(&path) else {
            continue; // Deleted since.
        };
        let unwritten = current == entry.read || holders.contains(entry.path.as_str());
        let time = entry.time.filter(|_| unwritten).unwrap_or(now);
        set_modified(&path, time)
            .map_err(|e| format!("setting the time of {}: {e}", entry.path))?;
    }
    Ok(())
}

/// Touches each path of `times` that differs from the pack and is no newer than `newest`, the
/// latest time in a folder about to be placed. Returns how many. The rest keep their times, so
/// the builds that already read them stay fresh.
pub(super) fn touch_older(
    checkout: &Path,
    times: &[Entry],
    newest: SystemTime,
) -> Result<usize, String> {
    let now = SystemTime::now();
    let mut touched = 0;
    for entry in times {
        let path = checkout.join(&entry.path);
        if entry.time.is_none() && modified(&path).is_some_and(|time| time <= newest) {
            set_modified(&path, now)
                .map_err(|e| format!("setting the time of {}: {e}", entry.path))?;
            touched += 1;
        }
    }
    Ok(touched)
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::symlink_metadata(path).and_then(|m| m.modified()).ok()
}

/// The time each path of the checkout gets for the pack of `built`: the pack's recorded time, no
/// later than `ceiling`, or the present time. The documentation of `seed_pack.rs` says which is
/// which.
pub(super) fn times(
    checkout: &Path,
    built: &Commit,
    manifest: &Manifest,
    ceiling: SystemTime,
) -> Result<Vec<Entry>, String> {
    times_scoped(checkout, built, manifest, ceiling, None)
}

/// Like [`times`], but when `prefixes` is `Some`, only records mtime entries for paths listed in
/// `manifest.times` or located under one of `prefixes`, leaving unrelated files untouched.
pub(super) fn times_scoped(
    checkout: &Path,
    built: &Commit,
    manifest: &Manifest,
    ceiling: SystemTime,
    prefixes: Option<&[String]>,
) -> Result<Vec<Entry>, String> {
    let git = |e: ignite_core::traits::Error| e.to_string();
    let recorded: HashMap<&str, u64> = manifest
        .times
        .iter()
        .map(|(path, nanos)| (normal(path), *nanos))
        .collect();
    let in_scope = |path: &str| {
        prefixes.is_none_or(|prefixes| {
            recorded.contains_key(path)
                || prefixes.iter().any(|prefix| {
                    let prefix = prefix.trim_end_matches('/');
                    !prefix.is_empty()
                        && (path == prefix || path.starts_with(&format!("{prefix}/")))
                })
        })
    };
    // The paths' own times come first, so a write that git's answers below miss shows as a
    // changed time in [`apply`].
    let mut files = Vec::new();
    for file in tracked::files(checkout).map_err(git)? {
        if !in_scope(&file) {
            continue;
        }
        if let Ok(meta) = fs::symlink_metadata(checkout.join(&file))
            && meta.is_file()
            && let Ok(read) = meta.modified()
        {
            files.push((file, read));
        }
    }
    let listed: HashSet<&str> = files.iter().map(|(file, _)| file.as_str()).collect();
    let mut dirs = Vec::new();
    for (path, nanos) in &manifest.times {
        let path = normal(path);
        if !listed.contains(path)
            && let Ok(meta) = fs::symlink_metadata(checkout.join(path))
            && meta.is_dir()
            && let Ok(read) = meta.modified()
        {
            dirs.push((path, *nanos, read));
        }
    }
    let leased = refs::head(checkout).map_err(git)?;
    let uncommitted = changed::uncommitted(checkout).map_err(git)?;
    let mut differing: HashSet<String> = changed::between(checkout, built, &leased)
        .map_err(git)?
        .into_iter()
        .collect();
    differing.extend(uncommitted.iter().cloned());
    let at = |nanos: u64| (UNIX_EPOCH + Duration::from_nanos(nanos)).min(ceiling);
    // An entry added to or deleted from a directory changes that directory's time, and that of
    // each directory above it up to one that both the pack and the checkout have.
    let mut moved = HashSet::new();
    let added_or_deleted = changed::added_or_deleted(checkout, built, &leased).map_err(git)?;
    for path in added_or_deleted
        .iter()
        .chain(&uncommitted)
        .filter(|path| in_scope(path))
    {
        let mut dir = parent(path);
        loop {
            moved.insert(dir.to_owned());
            if dir.is_empty() || (recorded.contains_key(dir) && checkout.join(dir).is_dir()) {
                break;
            }
            dir = parent(dir);
        }
    }
    let mut times = Vec::new();
    for (path, nanos, read) in dirs {
        times.push(Entry {
            path: path.to_owned(),
            time: (!moved.contains(path)).then(|| at(nanos)),
            read,
        });
    }
    for (path, read) in files {
        let nanos = recorded.get(path.as_str());
        let time = nanos.filter(|_| !differing.contains(&path)).map(|n| at(*n));
        times.push(Entry { path, time, read });
    }
    Ok(times)
}

/// `path` with no leading `./` or trailing `/`, and the root as the empty path.
fn normal(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    let path = path.strip_prefix("./").unwrap_or(path);
    if path == "." { "" } else { path }
}

/// The directory holding `path`, the root being the empty path.
fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |at| &path[..at])
}
