//! Sizes that one walk of the outputs found, so that later steps need not walk them again.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use super::ceiling::{Size, logical_file_bytes};

/// How little of an output must be left to free, as a share of its files' sizes, for its
/// deletion to be worthless.
const WORTHLESS_SHARE: u64 = 16;

/// What deleting some directories would free. Cargo keeps compiled crates in one directory that
/// several workspaces share, and gives each workspace's output directory hard links to the
/// programs in it. Deleting such an output directory frees almost nothing, because the shared
/// directory still holds the files.
#[derive(Debug, Default, Clone)]
pub(in crate::trees) struct Freeable {
    /// The size of every file, with files that share an inode counted once.
    total: u64,
    /// The size of the files that have no link outside the directories.
    bytes: u64,
    links: HashMap<(u64, u64), u64>,
}

impl Freeable {
    pub(in crate::trees) fn measure(dirs: &[PathBuf]) -> io::Result<Self> {
        let mut found = Self::default();
        let count = |_: &Path, meta: &fs::Metadata| {
            found.add(meta);
            0
        };
        measure_noting(dirs, count, &mut |_, _| ())?;
        Ok(found)
    }

    #[cfg(unix)]
    fn add(&mut self, meta: &fs::Metadata) {
        use std::os::unix::fs::MetadataExt as _;

        let mut met = 1;
        if meta.nlink() > 1 {
            let links = self.links.entry((meta.dev(), meta.ino())).or_default();
            *links += 1;
            met = *links;
        }
        if met == 1 {
            self.total = self.total.saturating_add(meta.len());
        }
        if met == meta.nlink() {
            self.bytes = self.bytes.saturating_add(meta.len());
        }
    }

    #[cfg(not(unix))]
    fn add(&mut self, meta: &fs::Metadata) {
        self.total = self.total.saturating_add(meta.len());
        self.bytes = self.bytes.saturating_add(meta.len());
    }

    pub(in crate::trees) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Whether nearly all the bytes would stay on the disk, held by links elsewhere. The next
    /// build would then have to make the directory again for no gain in space.
    pub(in crate::trees) fn is_worthless(&self) -> bool {
        self.bytes < self.total / WORTHLESS_SHARE
    }
}

/// The sizes of the directories that a cleanup later deletes one at a time, as its last walk of
/// the outputs found them: every incremental cache, and the directories in `wanted`. A size
/// stays true only while the lock that keeps commands off those directories is held.
#[derive(Default)]
pub(in crate::trees) struct Known {
    wanted: Vec<PathBuf>,
    bytes: HashMap<PathBuf, u64>,
    /// What deleting each directory in `wanted` would free.
    freeable: HashMap<PathBuf, Freeable>,
}

impl Known {
    /// Also notes what deleting each of `wanted` would free.
    pub(in crate::trees) fn noting(wanted: Vec<PathBuf>) -> Self {
        Self {
            wanted,
            ..Self::default()
        }
    }

    pub(in crate::trees) fn freeable(&self, path: &Path) -> Option<&Freeable> {
        self.freeable.get(path)
    }

    pub(in crate::trees) fn get(&self, path: &Path) -> Option<u64> {
        self.bytes.get(path).copied()
    }

    /// Measures `dirs` and notes the sizes met on the way, replacing those of an earlier walk.
    pub(super) fn walk(&mut self, size: Size, dirs: &[PathBuf]) -> io::Result<u64> {
        self.bytes.clear();
        self.freeable.clear();
        // Cleanups for room delete by logical size.
        let Size::Logical = size else {
            return size.measure(dirs);
        };
        let (wanted, freeable) = (&self.wanted, &mut self.freeable);
        let bytes = &mut self.bytes;
        let mut file_bytes = logical_file_bytes();
        let count = |path: &Path, meta: &fs::Metadata| {
            for dir in wanted.iter().filter(|dir| path.starts_with(dir)) {
                freeable.entry(dir.clone()).or_default().add(meta);
            }
            file_bytes(path, meta)
        };
        measure_noting(dirs, count, &mut |path, size| {
            let cache = path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "incremental");
            if cache {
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
