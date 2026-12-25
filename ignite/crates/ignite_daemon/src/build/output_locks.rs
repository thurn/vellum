//! Which commands may use a tree's build outputs at once.
//!
//! The tree's command lock is shared by a build and its supervisor, which keeps cleanup out
//! during daemon restarts. The locks here distinguish readers of published products from
//! commands replacing them. Each is a file beside the tree: one for the tree, and one for each
//! output directory. A command that names the directories it uses shares the tree's lock and
//! takes theirs, shared to read them and alone to replace them. A command that could write
//! anywhere, such as a raw Cargo command, takes the tree's lock alone.
//!
//! One lock for the tree made a build of the client wait for every command that read the
//! engine's programs. On release train 32 (December 23) the client's build waited three
//! minutes for the listing of the `oracle` checks, which reads nothing the client builds.

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use super::flight::STOP_RECHECK;
use super::{BuildManager, Plan, holders, lock};
use crate::steps;

/// How a command uses the output directories it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    Read,
    Replace,
}

/// The locks a command holds while it uses a tree's outputs, freed when dropped.
pub(crate) struct OutputLocks {
    _tree: File,
    _directories: Vec<Arc<File>>,
}

fn open(tree: &Path, suffix: &str) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_path(tree, suffix)?)
}

fn lock_path(tree: &Path, suffix: &str) -> io::Result<PathBuf> {
    let name = tree
        .file_name()
        .ok_or_else(|| io::Error::other("tree has no name"))?;
    let mut file = std::ffi::OsString::from(".");
    file.push(name);
    file.push(format!(".products{suffix}.lock"));
    Ok(tree.with_file_name(file))
}

/// The lock names of `directories`, sorted, so that every command takes them in one order.
/// The checkout volume can ignore case, so names that differ only in case are one lock.
pub(super) fn suffixes(directories: &[String]) -> BTreeSet<String> {
    directories
        .iter()
        .map(|directory| {
            let plain = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
            let name: String = directory.to_ascii_lowercase().chars().map(plain).collect();
            format!(".{name}")
        })
        .collect()
}

/// The lock of the whole tree. Taken alone, it keeps out every command that uses any output.
pub(crate) fn product_lock(tree: &Path) -> io::Result<File> {
    open(tree, "")
}

/// Waits until this command may use `directories` of `tree`, and holds them.
#[cfg(test)]
pub(crate) fn hold_outputs(
    tree: &Path,
    directories: &[String],
    how: Use,
) -> io::Result<OutputLocks> {
    hold_outputs_saying(tree, directories, how, &|| None)
}

/// [`hold_outputs`], showing the wait that `saying` words while a directory to be replaced is
/// held by another command.
pub(crate) fn hold_outputs_saying(
    tree: &Path,
    directories: &[String],
    how: Use,
    saying: &dyn Fn() -> Option<String>,
) -> io::Result<OutputLocks> {
    let whole = product_lock(tree)?;
    whole.lock_shared()?;
    let mut held = Vec::new();
    for suffix in suffixes(directories) {
        let file = open(tree, &suffix)?;
        match how {
            Use::Read => file.lock_shared()?,
            Use::Replace => lock_saying(&file, saying)?,
        }
        held.push(Arc::new(file));
    }
    Ok(OutputLocks {
        _tree: whole,
        _directories: held,
    })
}

/// Takes `file` alone, showing the wait that `saying` words if it has to wait.
pub(crate) fn lock_saying(file: &File, saying: &dyn Fn() -> Option<String>) -> io::Result<()> {
    if taken(file.try_lock())? {
        return Ok(());
    }
    let _waiting = saying().map(steps::waiting);
    file.lock()
}

fn taken(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

impl BuildManager {
    /// Holds `outputs` of the tree at `path` for a build that replaces them, or returns `None`
    /// while another command uses one. The flight table has already excluded every other build
    /// of an overlapping output, so builds of this process may share a directory's lock.
    pub(super) fn try_writer(
        &self,
        path: &Path,
        outputs: &[String],
    ) -> io::Result<Option<OutputLocks>> {
        let whole = product_lock(path)?;
        if !taken(whole.try_lock_shared())? {
            return Ok(None);
        }
        let mut state = lock(&self.state);
        let writers = &mut state.pending.writers;
        writers.retain(|_, entry| entry.strong_count() > 0);
        let mut held = Vec::new();
        for suffix in suffixes(outputs) {
            let name = lock_path(path, &suffix)?;
            if let Some(existing) = writers.get(&name).and_then(Weak::upgrade) {
                held.push(existing);
                continue;
            }
            let file = open(path, &suffix)?;
            if !taken(file.try_lock())? {
                return Ok(None);
            }
            let file = Arc::new(file);
            writers.insert(name, Arc::downgrade(&file));
            held.push(file);
        }
        Ok(Some(OutputLocks {
            _tree: whole,
            _directories: held,
        }))
    }

    pub(super) fn writer(
        &self,
        plan: &Plan,
        stopped: &dyn Fn() -> bool,
    ) -> io::Result<Option<OutputLocks>> {
        if !self.tracks_compiled_outputs(plan) {
            return Ok(None);
        }
        let files = || self.git.tree_id(&plan.path).ok();
        let mut waiting = holders::OutputsWait::new(
            &plan.path,
            Some(&plan.product.outputs),
            format!("published products in use in {}", plan.request.tree),
            &files,
        );
        while !stopped() {
            if let Some(guard) = self.try_writer(&plan.path, &plan.product.outputs)? {
                return Ok(Some(guard));
            }
            waiting.still_waiting();
            std::thread::sleep(STOP_RECHECK);
        }
        Err(io::Error::other("stopped waiting for published products"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The listing of a family that reads one product's programs no longer holds up the build
    /// of another product, or a reader of it. It still holds up a build of what it reads and a
    /// command that could write anywhere.
    #[test]
    fn a_reader_of_one_directory_leaves_the_others_to_builds() {
        let tree = ignite_core::test_files::temp_dir()
            .join(format!("output-locks-{}", std::process::id()));
        std::fs::create_dir_all(&tree).unwrap();
        let free = |directory: &str| {
            let file = open(
                &tree,
                &suffixes(&[directory.to_owned()]).pop_first().unwrap(),
            );
            taken(file.unwrap().try_lock()).unwrap()
        };
        let whole = || taken(product_lock(&tree).unwrap().try_lock()).unwrap();
        let engine = ["engine/target/debug".to_owned()];
        let reader = hold_outputs(&tree, &engine, Use::Read).unwrap();
        let second_reader = hold_outputs(&tree, &engine, Use::Read).unwrap();
        assert!(!free("engine/target/debug"));
        assert!(!free("Engine/Target/Debug"));
        assert!(!whole());
        let client = ["client/target/debug".to_owned()];
        let build = hold_outputs(&tree, &client, Use::Replace).unwrap();
        assert!(!free("client/target/debug"));
        drop((reader, second_reader));
        assert!(free("engine/target/debug") && !whole());
        drop(build);
        assert!(whole());
    }
}
