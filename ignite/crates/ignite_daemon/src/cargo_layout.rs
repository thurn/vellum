//! Cargo keeps a unit's fingerprint, outputs and build script run together since 1.101.
//! Older profiles share one output directory among all units.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) const FINGERPRINT_LOG: &str =
    "cargo::compiler::fingerprint=debug,cargo::core::compiler::fingerprint=debug";
const FINGERPRINTS: &str = ".fingerprint";

pub(crate) fn is_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

/// The profile directories of the Cargo target directory `target`: those one or two levels
/// under it that hold a fingerprint folder (`<target>/<profile>` and
/// `<target>/<triple>/<profile>`), and the same in each target directory nested in it, which
/// Cargo marks with its `CACHEDIR.TAG`.
///
/// A check that gives its build its own target directory inside a product's output keeps its
/// cross-compiled units three levels down (`<target>/<own>/<triple>/<profile>`). When only two
/// levels were searched, a seed copied those units but left the donor tree's paths in them, so
/// their build scripts' `rerun-if-changed` named the donor's files. The donor checked out other
/// commits, those files changed, and the next run in the seeded tree reran the build scripts
/// and checked every crate above them again: a phone-target clippy run that takes about 10 CPU
/// seconds after a one-crate edit took about 110 in a seeded tree.
pub(crate) fn profile_dirs(target: &Path) -> Vec<PathBuf> {
    profiles(target, is_build_profile)
}

/// A failed compile may have left only its incremental cache or some loose objects.
pub(crate) fn repair_profiles(target: &Path) -> Vec<PathBuf> {
    profiles(target, |p| {
        is_build_profile(p) || is_dir(&p.join("deps")) || is_dir(&p.join("incremental"))
    })
}

fn profiles(target: &Path, matches: fn(&Path) -> bool) -> Vec<PathBuf> {
    if !is_dir(target) {
        return Vec::new();
    }
    // With a separate build directory, a product can name the artifact profile itself.
    // Its fingerprints live in the build directory, but donor copies still need its lock.
    if is_artifact_profile(target) || matches(target) {
        return vec![target.to_owned()];
    }
    let mut found = profiles_under(target, matches);
    for child in children(target) {
        if !matches(&child) && child.join("CACHEDIR.TAG").is_file() {
            found.extend(profiles_under(&child, matches));
        }
    }
    found.sort();
    found.dedup();
    found
}

/// The directories one or two levels under `target` that hold a fingerprint folder.
fn profiles_under(target: &Path, matches: fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for child in children(target) {
        if matches(&child) {
            found.push(child);
            continue;
        }
        found.extend(
            children(&child)
                .into_iter()
                .filter(|grandchild| matches(grandchild)),
        );
    }
    found
}

/// The directories directly in `dir`, without following a symbolic link to it.
pub(crate) fn children(dir: &Path) -> Vec<PathBuf> {
    if !is_dir(dir) {
        return Vec::new();
    }
    fs::read_dir(dir).map_or_default(|entries| {
        entries
            .filter_map(io::Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.path())
            .collect()
    })
}

pub(crate) fn is_artifact_profile(dir: &Path) -> bool {
    is_dir(dir) && dir.join(".cargo-artifact-lock").is_file()
}

pub(crate) fn is_build_profile(profile: &Path) -> bool {
    is_dir(&profile.join(FINGERPRINTS))
        || (fs::symlink_metadata(profile.join(".cargo-build-lock"))
            .is_ok_and(|meta| meta.is_file())
            && is_dir(&profile.join("build")))
}

/// The profile of an artifact named in a Cargo diagnostic, after normalizing separators.
pub(crate) fn artifact_profile(path: &str) -> Option<&str> {
    let (folder, _) = path.rsplit_once('/')?;
    if let Some(profile) = folder.strip_suffix("/deps") {
        return Some(profile);
    }
    let (profile, unit) = folder.strip_suffix("/out")?.rsplit_once("/build/")?;
    let (_, hash) = unit.split_once('/')?;
    (hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(profile)
}

/// Whether a file in a unit folder belongs to `unit` (`<crate>-<hash>`): `libfoo-1a2b.rlib`,
/// `foo-1a2b.d` and `foo-1a2b` all belong to `foo-1a2b`.
fn belongs(file: &str, unit: &str) -> bool {
    let stem = file.split('.').next().unwrap_or(file);
    stem == unit || stem.strip_prefix("lib") == Some(unit)
}

#[derive(Debug)]
pub(crate) struct UnitPaths {
    /// Package and hash, also the name of a legacy fingerprint directory.
    pub name: String,
    pub fingerprint: PathBuf,
    /// The directory owned by this unit alone, absent in the old layout.
    pub directory: Option<PathBuf>,
}

impl UnitPaths {
    pub fn legacy(profile: &Path, name: String) -> Self {
        Self {
            fingerprint: profile.join(FINGERPRINTS).join(&name),
            name,
            directory: None,
        }
    }

    /// Decode the same paths from Cargo's trace as from a directory walk. A trace
    /// only selects units to keep. Deletion always uses paths found on disk.
    pub fn from_fingerprint(path: &Path) -> Option<Self> {
        let parent = path.parent()?;
        let (name, directory) = if parent.ends_with(FINGERPRINTS) {
            (path.file_name()?.to_str()?.to_owned(), None)
        } else {
            let package = parent.parent()?;
            if !path.ends_with("fingerprint") || !package.parent()?.ends_with("build") {
                return None;
            }
            let hash = parent.file_name()?.to_str()?;
            if !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            (
                format!("{}-{hash}", package.file_name()?.to_str()?),
                Some(parent.to_owned()),
            )
        };
        Some(Self {
            name,
            fingerprint: path.to_owned(),
            directory,
        })
    }

    /// Remove the fingerprint first. A partial deletion must never leave Cargo
    /// trusting a unit with missing outputs.
    pub fn delete(&self, profile: &Path, deleted: &mut Vec<PathBuf>) -> io::Result<()> {
        remove(&self.fingerprint, deleted)?;
        if let Some(dir) = &self.directory {
            return remove(dir, deleted);
        }
        for folder in ["deps", "build"] {
            let dir = profile.join(folder);
            if !is_dir(&dir) {
                continue;
            }
            for file in fs::read_dir(dir)? {
                let file = file?;
                if belongs(&file.file_name().to_string_lossy(), &self.name) {
                    remove(&file.path(), deleted)?;
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn remove(path: &Path, deleted: &mut Vec<PathBuf>) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path)?,
        Ok(_) => fs::remove_file(path)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    deleted.push(path.to_owned());
    Ok(())
}

/// Include incomplete builds so that repair can clear a unit whose fingerprint is missing.
pub(crate) fn build_units(profile: &Path) -> impl Iterator<Item = UnitPaths> {
    children(&profile.join("build"))
        .into_iter()
        .flat_map(|package| children(&package))
        .filter(|dir| is_dir(&dir.join("fingerprint")) || is_dir(&dir.join("out")))
        .filter_map(|dir| UnitPaths::from_fingerprint(&dir.join("fingerprint")))
}

pub(crate) fn units(profile: &Path) -> Vec<UnitPaths> {
    let current: Vec<_> = build_units(profile)
        .filter(|u| is_dir(&u.fingerprint))
        .collect();
    if !current.is_empty() {
        return current;
    }
    children(&profile.join(FINGERPRINTS))
        .iter()
        .filter_map(|path| UnitPaths::from_fingerprint(path))
        .collect()
}

/// Cargo 1.101 never reads the old programs. Require evidence of the new layout
/// before discarding them, since older Cargo versions also wrote the lock files.
pub(crate) fn remove_legacy(profile: &Path) -> io::Result<bool> {
    let fingerprints = profile.join(FINGERPRINTS);
    let deps = profile.join("deps");
    if (!is_dir(&fingerprints) && !is_dir(&deps)) || build_units(profile).next().is_none() {
        return Ok(false);
    }
    let mut deleted = Vec::new();
    remove(&fingerprints, &mut deleted)?;
    remove(&deps, &mut deleted)?;
    Ok(!deleted.is_empty())
}
