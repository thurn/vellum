//! Sizes that one walk of the outputs found, so that later steps need not walk them again.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use super::ceiling::{Size, logical_file_bytes};

/// The sizes of the directories that a cleanup later deletes one at a time, as its last walk of
/// the outputs found them: every incremental cache, and the directories in `wanted`. A size
/// stays true only while the lock that keeps commands off those directories is held.
#[derive(Default)]
pub(in crate::trees) struct Known {
    wanted: Vec<PathBuf>,
    bytes: HashMap<PathBuf, u64>,
}

impl Known {
    /// Also notes the sizes of `wanted`.
    pub(in crate::trees) fn noting(wanted: Vec<PathBuf>) -> Self {
        Self {
            wanted,
            bytes: HashMap::new(),
        }
    }

    pub(in crate::trees) fn get(&self, path: &Path) -> Option<u64> {
        self.bytes.get(path).copied()
    }

    /// Measures `dirs` and notes the sizes met on the way, replacing those of an earlier walk.
    pub(super) fn walk(&mut self, size: Size, dirs: &[PathBuf]) -> io::Result<u64> {
        self.bytes.clear();
        // Cleanups for room delete by logical size.
        let Size::Logical = size else {
            return size.measure(dirs);
        };
        let (wanted, bytes) = (&self.wanted, &mut self.bytes);
        measure_noting(dirs, logical_file_bytes(), &mut |path, size| {
            let cache = path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "incremental");
            if cache || wanted.iter().any(|wanted| wanted == path) {
                bytes.insert(path.to_owned(), size);
            }
        })
    }
}

/// As [`measure`], telling `note` the size of every directory the walk finishes.
pub(super) fn measure_noting(
    dirs: &[PathBuf],
    mut file_bytes: impl FnMut(&Path, &fs::Metadata) -> u64,
    note: &mut dyn FnMut(&Path, u64),
) -> io::Result<u64> {
    dirs.iter()
        .filter(|path| {
            !dirs
                .iter()
                .any(|parent| parent != *path && path.starts_with(parent))
        })
        .try_fold(0_u64, |sum, path| {
            #[cfg(test)]
            crate::trees::tests::record_size_scan(path);
            bytes(path, &mut file_bytes, note).map(|bytes| sum.saturating_add(bytes))
        })
}

fn bytes(
    path: &Path,
    file_bytes: &mut impl FnMut(&Path, &fs::Metadata) -> u64,
    note: &mut dyn FnMut(&Path, u64),
) -> io::Result<u64> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    if meta.is_dir() {
        // A build measuring another product's output can see Cargo replace a directory
        // between reading its metadata and opening it.
        let mut entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(error),
        };
        let total = entries.try_fold(0_u64, |sum, entry| {
            bytes(&entry?.path(), file_bytes, note).map(|bytes| sum.saturating_add(bytes))
        })?;
        note(path, total);
        return Ok(total);
    }
    Ok(if meta.is_file() {
        file_bytes(path, &meta)
    } else {
        0
    })
}
