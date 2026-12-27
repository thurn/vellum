//! Rewriting absolute paths in copied Cargo build metadata.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::super::disk::profile_dirs;
use super::copy::set_modified;
use super::swap::remove;

/// The two roots as path prefixes, each ending in `/`.
pub(in crate::trees) fn path_pair(from: &Path, to: &Path) -> (Vec<u8>, Vec<u8>) {
    let prefix = |path: &Path| format!("{}/", path.to_string_lossy()).into_bytes();
    (prefix(from), prefix(to))
}

/// Rewrites the donor's paths to the tree's in the Cargo target directory `target`: in each
/// unit's dependency files and each build script's recorded output. A dependency file that
/// cannot be rewritten has its unit's fingerprint folder deleted, so the unit is rebuilt.
pub(in crate::trees) fn rewrite_target(
    target: &Path,
    pairs: &[(Vec<u8>, Vec<u8>)],
) -> io::Result<()> {
    for profile in profile_dirs(target) {
        for unit in read_dir_paths(&profile.join(".fingerprint")) {
            for file in read_dir_paths(&unit) {
                let named = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !named.starts_with("dep-") {
                    continue;
                }
                let data = fs::read(&file)?;
                match pairs.iter().try_fold(data.clone(), |data, (old, new)| {
                    rewrite_dep_info(&data, old, new)
                }) {
                    Some(new) if new == data => {}
                    Some(new) => rewrite_file(&file, &new)?,
                    None => {
                        remove(&unit)?;
                        break;
                    }
                }
            }
        }
        for script in read_dir_paths(&profile.join("build")) {
            for name in ["output", "root-output"] {
                let file = script.join(name);
                let Ok(data) = fs::read(&file) else {
                    continue;
                };
                let new = pairs
                    .iter()
                    .fold(data.clone(), |data, (old, new)| replace(&data, old, new));
                if new != data {
                    rewrite_file(&file, &new)?;
                }
            }
        }
    }
    Ok(())
}

fn read_dir_paths(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .map_or_default(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
}

/// Writes `data` to `file`, keeping its modification time: Cargo compares a dependency file's
/// time with the files it lists.
fn rewrite_file(file: &Path, data: &[u8]) -> io::Result<()> {
    let modified = fs::metadata(file)?.modified()?;
    fs::write(file, data)?;
    set_modified(file, modified)
}

pub(super) fn replace(data: &[u8], old: &[u8], new: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut rest = data;
    while let Some(at) = find(rest, old) {
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(new);
        rest = &rest[at + old.len()..];
    }
    out.extend_from_slice(rest);
    out
}

fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    data.windows(needle.len()).position(|w| w == needle)
}

/// `data`, a Cargo dependency file, with each path that starts with `old` starting with `new`
/// instead. Cargo writes each path as its length in four little-endian bytes followed by its
/// bytes, so a path that starts with `old` starts right after its length, and the length
/// changes with the prefix. `None` when an occurrence is not where a path starts, which means
/// the format is not the one this reads.
pub(super) fn rewrite_dep_info(data: &[u8], old: &[u8], new: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len());
    let mut done = 0;
    while let Some(found) = find(&data[done..], old) {
        let at = done + found;
        let start = at.checked_sub(4)?;
        if start < done {
            return None;
        }
        let length = usize::try_from(u32::from_le_bytes(data[start..at].try_into().ok()?)).ok()?;
        if length < old.len() || at + length > data.len() {
            return None;
        }
        out.extend_from_slice(&data[done..start]);
        let new_length = u32::try_from(length - old.len() + new.len()).ok()?;
        out.extend_from_slice(&new_length.to_le_bytes());
        out.extend_from_slice(new);
        out.extend_from_slice(&data[at + old.len()..at + length]);
        done = at + length;
    }
    out.extend_from_slice(&data[done..]);
    Some(out)
}
