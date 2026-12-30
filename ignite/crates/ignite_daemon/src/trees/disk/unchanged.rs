//! Whether a tree's targets have changed since a trim that found nothing to delete.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::SystemTime;
use std::{fs, io};

/// How far below an output directory Cargo adds what a trim can delete:
/// `target/<triple>/<profile>/incremental/<crate>`.
const DEPTH: usize = 4;

/// Each directory of the targets and when an entry was last added to, removed from or renamed in
/// it. No file is measured, so reading this costs far less than a trim.
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::trees) struct Targets(BTreeSet<(PathBuf, SystemTime)>);

impl Targets {
    /// What `dirs` hold now, or `None` if they could not be read, which never counts as
    /// unchanged.
    pub(in crate::trees) fn read(dirs: &[PathBuf]) -> Option<Targets> {
        #[cfg(test)]
        crate::trees::tests::note_target_walk();
        let mut found = BTreeSet::new();
        let mut pending: Vec<_> = dirs.iter().map(|dir| (dir.clone(), 0)).collect();
        while let Some((dir, depth)) = pending.pop() {
            let meta = match fs::symlink_metadata(&dir) {
                Ok(meta) if meta.is_dir() => meta,
                Ok(_) => continue,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(_) => return None,
            };
            if depth < DEPTH {
                for entry in fs::read_dir(&dir).ok()? {
                    let entry = entry.ok()?;
                    if entry.file_type().ok()?.is_dir() {
                        pending.push((entry.path(), depth + 1));
                    }
                }
            }
            found.insert((dir, meta.modified().ok()?));
        }
        Some(Targets(found))
    }
}
