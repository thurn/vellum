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

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, Weak};

use ignite_core::traits::BuildResult;

use super::execute::record_output_wait;
use super::flight::{FlightGuard, STOP_RECHECK, Turn};
use super::room::PreparedBuild;
use super::{BuildManager, NOT_STARTED, Plan, State, holders, lock};

/// How a command uses the output directories it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    Read,
    Replace,
    /// Replaces the directories it names except these, which it only reads.
    ReplaceBut(Vec<String>),
    /// Reads current outputs on a landing, sharing only the named crates with other Cargo runs.
    Cargo(Vec<String>),
}

impl Use {
    /// Each lock name and whether it is exclusive. A landing's current Cargo command
    /// can run beside live readers. Keep Cargo commands of the same profile serialized
    /// on a separate lock. Directory suffixes contain no dots after the leading one.
    pub(super) fn locks(&self, directories: &[String]) -> BTreeMap<String, bool> {
        let shared = match self {
            Self::Read | Self::Replace => BTreeSet::new(),
            Self::ReplaceBut(shared) | Self::Cargo(shared) => suffixes(shared),
        };
        let mut locks = BTreeMap::new();
        for name in suffixes(directories) {
            let own = !shared.contains(&name);
            if own && matches!(self, Self::Cargo(_)) {
                locks.insert(format!(".cargo{name}"), true);
            }
            let exclusive = *self == Self::Replace || (own && matches!(self, Self::ReplaceBut(_)));
            locks.insert(name, exclusive);
        }
        locks
    }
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
    how: &Use,
) -> io::Result<OutputLocks> {
    hold_outputs_saying(tree, Some(directories), how, "test", &|| None, &|| false)
}

/// A check that needs several directories must not pin the first while it waits for
/// the last. Drop the partial set on contention so a stopped check leaves no locks.
pub(crate) fn try_outputs(
    tree: &Path,
    directories: Option<&[String]>,
    how: &Use,
) -> io::Result<Option<OutputLocks>> {
    let whole = product_lock(tree)?;
    let locked = if directories.is_some() {
        whole.try_lock_shared()
    } else {
        whole.try_lock()
    };
    if !taken(locked)? {
        return Ok(None);
    }
    let mut held = Vec::new();
    for (suffix, exclusive) in how.locks(directories.unwrap_or_default()) {
        let file = open(tree, &suffix)?;
        let locked = if exclusive {
            file.try_lock()
        } else {
            file.try_lock_shared()
        };
        if !taken(locked)? {
            return Ok(None);
        }
        held.push(Arc::new(file));
    }
    Ok(Some(OutputLocks {
        _tree: whole,
        _directories: held,
    }))
}

/// An unnamed writer replaces outputs anywhere in the tree.
pub(crate) fn hold_outputs_saying(
    tree: &Path,
    directories: Option<&[String]>,
    how: &Use,
    product: &str,
    files: &dyn Fn() -> Option<String>,
    stopped: &dyn Fn() -> bool,
) -> io::Result<OutputLocks> {
    let mut wait = None;
    loop {
        if stopped() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "stopped waiting for build outputs",
            ));
        }
        if let Some(locks) = try_outputs(tree, directories, how)? {
            return Ok(locks);
        }
        if *how != Use::Read {
            wait.get_or_insert_with(|| {
                holders::OutputsWait::new(
                    tree,
                    directories,
                    how.clone(),
                    format!("published products in use before {product}"),
                    files,
                )
            })
            .still_waiting(product);
        }
        std::thread::sleep(STOP_RECHECK);
    }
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

    /// Holds the outputs of `plan` for its build, whose slot and room are `prepared`.
    ///
    /// While commands read them, the build cannot start, so it gives up what it reserved: its
    /// flight stands aside and `prepared` is freed. A build of another product that shares only
    /// the directories nobody reads then goes first. Until it did, the build of a client that
    /// waited for a reader of the client's programs also held the directory of compiled crates,
    /// and the engine's tests, which nothing was reading, waited with it.
    pub(super) fn writer(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
        prepared: &mut Option<PreparedBuild>,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Option<OutputLocks>, BuildResult> {
        if !self.tracks_compiled_outputs(plan) {
            return Ok(None);
        }
        let failed = |error: &dyn std::fmt::Display| {
            self.failure(&plan.request.product, &format!("{NOT_STARTED}{error}"))
        };
        loop {
            let taken = self.try_writer(&plan.path, &plan.product.outputs);
            if let Some(locks) = taken.map_err(|error| failed(&error))? {
                return Ok(Some(locks));
            }
            *prepared = None;
            guard.stand_aside();
            if !self.wait_for_turn(plan, guard, stopped) {
                return Err(failed(&"stopped waiting for published products"));
            }
            *prepared = self.prepare_space(plan, guard, stopped)?;
        }
    }

    /// Waits until the flight of `guard`, which stands aside, has its outputs reserved again.
    /// Returns `false` once `stopped`.
    pub(super) fn wait_for_turn(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
        stopped: &dyn Fn() -> bool,
    ) -> bool {
        let files = || self.git.tree_id(&plan.path).ok();
        let mut readers = None;
        let mut build = None;
        while !stopped() {
            let waiting_on_build = match guard.take_turn(plan) {
                Turn::Ours => return true,
                Turn::Build(flight, request) => {
                    readers = None;
                    record_output_wait(&mut build, &flight, &request, &plan.request);
                    true
                }
                Turn::Readers => {
                    build = None;
                    readers
                        .get_or_insert_with(|| {
                            holders::OutputsWait::new(
                                &plan.path,
                                Some(&plan.product.outputs),
                                Use::Replace,
                                format!("published products in use in {}", plan.request.tree),
                                &files,
                            )
                        })
                        .still_waiting(&plan.request.product);
                    false
                }
            };
            if waiting_on_build {
                // Wake as soon as the blocking build finishes instead of waiting out the poll.
                let state = lock(&self.state);
                let _ = self
                    .ended
                    .wait_timeout(state, STOP_RECHECK)
                    .unwrap_or_else(PoisonError::into_inner);
            } else {
                std::thread::sleep(STOP_RECHECK);
            }
        }
        false
    }
}

impl State {
    /// Whether a build could hold `outputs` of the tree at `path` now: no command reads them and
    /// no build has them. Nothing stays locked. An error counts as not free, and the build that
    /// asks meets it again when it takes the locks.
    pub(super) fn outputs_free(&self, path: &Path, outputs: &[String]) -> bool {
        let free = |suffix: &String| {
            let name = lock_path(path, suffix)?;
            let writers = &self.pending.writers;
            if writers
                .get(&name)
                .is_some_and(|held| held.strong_count() > 0)
            {
                return Ok(false);
            }
            taken(open(path, suffix)?.try_lock())
        };
        let whole = || taken(product_lock(path)?.try_lock_shared());
        whole().unwrap_or(false) && suffixes(outputs).iter().all(|s| free(s).unwrap_or(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_check_leaves_no_partial_set_while_waiting_for_a_writer() {
        let tree = ignite_core::test_files::temp_dir()
            .join(format!("stopped-reader-{}", std::process::id()));
        std::fs::create_dir_all(&tree).unwrap();
        let both = ["first".to_owned(), "second".to_owned()];
        let writer = hold_outputs(&tree, &both[1..], &Use::Replace).unwrap();
        let tried = std::cell::Cell::new(false);
        let stopped = || {
            if !tried.replace(true) {
                return false;
            }
            assert!(
                try_outputs(&tree, Some(&both[..1]), &Use::Replace)
                    .unwrap()
                    .is_some()
            );
            true
        };
        let result =
            hold_outputs_saying(&tree, Some(&both), &Use::Read, "checks", &|| None, &stopped);
        assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::Interrupted));
        drop(writer);
        assert!(product_lock(&tree).unwrap().try_lock().is_ok());
    }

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
        let reader = hold_outputs(&tree, &engine, &Use::Read).unwrap();
        let second_reader = hold_outputs(&tree, &engine, &Use::Read).unwrap();
        assert!(!free("engine/target/debug"));
        assert!(!free("Engine/Target/Debug"));
        assert!(!whole());
        let client = ["client/target/debug".to_owned()];
        let build = hold_outputs(&tree, &client, &Use::Replace).unwrap();
        assert!(!free("client/target/debug"));
        drop((reader, second_reader));
        assert!(free("engine/target/debug") && !whole());
        drop(build);
        assert!(whole());
    }
}
