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
//!
//! A directory of compiled crates that several products share has a second lock, `kept`. A build
//! that takes the first alone may add crates there, and one that also takes the second alone may
//! delete them. A landing's test command holds both until its tests start, and then only `kept`.
//! Cargo names each compiled file after its package, profile and features, and a landing's files
//! do not change, so a build of another product leaves the test programs as they are. A build of
//! the same product replaces its other directories, which the command holds to the end. Before
//! this lock, the client's build waited for the last of the engine's tests, long after Cargo.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, Weak};

use ignite_core::traits::BuildResult;

use super::execute::{outputs_overlap, record_output_wait};
use super::flight::{FlightGuard, STOP_RECHECK, Turn};
use super::room::PreparedBuild;
use super::{BuildManager, NOT_STARTED, Plan, State, holders, lock, repair};

/// How a command uses the output directories it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    Read,
    /// Reads the directories it names, letting builds of other products add to these shared
    /// directories of compiled crates while keeping files there from deletion.
    ReadKept(Vec<String>),
    Replace,
    /// Replaces the directories it names except these shared directories of compiled crates,
    /// which it only reads while Cargo may still run.
    ReplaceBut(Vec<String>),
    /// [`Use::ReplaceBut`] once Cargo has ended and only test programs run: builds of other
    /// products may add to the named crates, while this command still keeps its own directories
    /// alone and keeps the shared crates from deletion.
    KeptReplace(Vec<String>),
    /// Reads current outputs on a landing, sharing only the named crates with other Cargo runs.
    Cargo(Vec<String>),
    /// [`Use::Cargo`] once Cargo has ended and only test programs run: builds of other products
    /// may add to the named crates, but nothing may delete there.
    Kept(Vec<String>),
    /// A build that adds to these directories of crates and replaces the others it names.
    AddTo(Vec<String>),
}

/// The second lock of the directory whose lock is `name`, which keeps its files from deletion.
fn kept(name: &str) -> String {
    format!(".kept{name}")
}

impl Use {
    /// How a build that writes `outputs` of `tree` uses them. It clears what an earlier build
    /// left unfinished first, and has to keep every reader out for that.
    pub(super) fn build(tree: &Path, outputs: &[String]) -> Self {
        let crates = shared_crates(&[outputs]);
        let suspect = |output: &String| repair::is_suspect(&tree.join(output));
        if crates.is_empty() || outputs.iter().any(suspect) {
            Self::Replace
        } else {
            Self::AddTo(crates)
        }
    }

    /// Each lock name and whether it is exclusive. A landing's current Cargo command
    /// can run beside live readers. Keep Cargo commands of the same profile serialized
    /// on a separate lock. Directory suffixes contain no dots after the leading one.
    pub(super) fn locks(&self, directories: &[String]) -> BTreeMap<String, bool> {
        let shared = match self {
            Self::Read | Self::Replace => BTreeSet::new(),
            Self::ReadKept(shared)
            | Self::ReplaceBut(shared)
            | Self::KeptReplace(shared)
            | Self::Cargo(shared)
            | Self::Kept(shared)
            | Self::AddTo(shared) => suffixes(shared),
        };
        let mut locks = BTreeMap::new();
        for name in suffixes(directories) {
            let own = !shared.contains(&name);
            match self {
                Self::ReadKept(_) | Self::Kept(_) | Self::KeptReplace(_) if !own => {
                    locks.insert(kept(&name), false);
                    continue;
                }
                Self::Cargo(_) | Self::ReplaceBut(_) if !own => {
                    locks.insert(kept(&name), false);
                }
                Self::Cargo(_) | Self::Kept(_) => {
                    locks.insert(format!(".cargo{name}"), true);
                }
                Self::Replace | Self::ReplaceBut(_) | Self::KeptReplace(_) | Self::AddTo(_)
                    if own =>
                {
                    locks.insert(kept(&name), true);
                }
                _ => {}
            }
            let exclusive = match self {
                Self::Replace | Self::AddTo(_) => true,
                Self::ReplaceBut(_) | Self::KeptReplace(_) => own,
                Self::Read | Self::ReadKept(_) | Self::Cargo(_) | Self::Kept(_) => false,
            };
            locks.insert(name, exclusive);
        }
        locks
    }
}

/// The directories of compiled crates that a Cargo command using products with these `outputs`
/// shares with commands of other products while it compiles nothing.
///
/// Only the first directory of a product with others qualifies. The command still holds the
/// others alone, so no two commands of one product run at once. Without that, sources edited
/// while the second waited for cores would make its Cargo replace the test programs that the
/// first was still running.
pub(crate) fn shared_crates(outputs: &[&[String]]) -> Vec<String> {
    let mut crates: Vec<String> = Vec::new();
    for product in outputs {
        let [first, _, ..] = product else {
            continue;
        };
        let own = |outputs: &&[String]| {
            let mut own = outputs.iter().skip(usize::from(outputs.len() > 1));
            own.any(|output| outputs_overlap(output, first))
        };
        if !crates.contains(first) && !outputs.iter().any(own) {
            crates.push(first.clone());
        }
    }
    crates
}

/// The locks a command holds while it uses a tree's outputs, freed when dropped.
pub(crate) struct OutputLocks {
    // Dropped first, so that no record outlives the locks it describes.
    record: Option<holders::Holding>,
    _tree: File,
    directories: BTreeMap<String, Arc<File>>,
    /// Whether nothing else uses the directories, so that files there may be deleted.
    alone: bool,
}

impl OutputLocks {
    /// Lets builds add to `crates`, whose files stay kept.
    pub(crate) fn let_builds_add(&mut self, crates: &[String]) {
        for name in suffixes(crates) {
            self.directories.remove(&name);
        }
    }

    /// Stops holding every directory but `directories`, which the command still uses as `how`
    /// says.
    pub(crate) fn keep_only(&mut self, directories: &[String], how: &Use) {
        let kept = how.locks(directories);
        self.directories.retain(|name, _| kept.contains_key(name));
    }

    /// Holds what `other` holds too.
    pub(crate) fn join(&mut self, other: Self) {
        self.directories.extend(other.directories);
    }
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
    let mut held = BTreeMap::new();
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
        held.insert(suffix, Arc::new(file));
    }
    Ok(Some(OutputLocks {
        record: None,
        _tree: whole,
        directories: held,
        alone: directories.is_none() || *how == Use::Replace,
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
    /// while another command uses one. Builds of this process share a directory's lock.
    /// The flight table decides which one may write.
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
        let how = Use::build(path, outputs);
        let mut held = BTreeMap::new();
        for suffix in how.locks(outputs).into_keys() {
            let name = lock_path(path, &suffix)?;
            if let Some(existing) = writers.get(&name).and_then(Weak::upgrade) {
                held.insert(suffix, existing);
                continue;
            }
            let file = open(path, &suffix)?;
            if !taken(file.try_lock())? {
                return Ok(None);
            }
            let file = Arc::new(file);
            writers.insert(name, Arc::downgrade(&file));
            held.insert(suffix, file);
        }
        Ok(Some(OutputLocks {
            record: None,
            _tree: whole,
            directories: held,
            alone: how == Use::Replace,
        }))
    }

    /// [`Self::try_writer`] for the build of `plan`, which a command that waits for the
    /// outputs can then name.
    pub(super) fn try_plan(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
    ) -> io::Result<Option<OutputLocks>> {
        let outputs = &plan.product.outputs;
        let mut locks = self.try_writer(&plan.path, outputs)?;
        if let Some(locks) = &mut locks {
            if !guard.claim_outputs() {
                return Ok(None);
            }
            locks.record = holders::record_build(
                &plan.path,
                &plan.request.product,
                outputs,
                &Use::build(&plan.path, outputs),
            );
        }
        Ok(locks)
    }

    /// Clears what an earlier build left unfinished in the outputs of `plan`, unless commands
    /// may be reading them. The mark then stays for a build that has them alone.
    pub(super) fn clear_unfinished(plan: &Plan, outputs: Option<&OutputLocks>) {
        if outputs.is_none_or(|locks| locks.alone) {
            for output in &plan.product.outputs {
                let target = plan.path.join(output);
                // A tool can still find an old program in deps before the next disk
                // sweep. Only walk Cargo outputs while we hold them exclusively.
                if target.join("CACHEDIR.TAG").is_file()
                    || crate::cargo_layout::is_build_profile(&target)
                {
                    for profile in crate::cargo_layout::profile_dirs(&target) {
                        let _ = crate::cargo_layout::remove_legacy(&profile);
                    }
                }
                repair::clear_if_suspect(&target);
            }
        }
    }

    /// Makes the build of `plan`, which added to a directory of crates, hold its outputs alone,
    /// so that it may delete damaged crates there. It gives the outputs up before it waits, so
    /// a test command that needs Cargo again gets its turn. The flight keeps other builds out.
    pub(super) fn hold_alone(
        &self,
        plan: &Plan,
        outputs: &mut Option<OutputLocks>,
        stopped: &dyn Fn() -> bool,
    ) -> Result<(), BuildResult> {
        if outputs.as_ref().is_none_or(|locks| locks.alone) {
            return Ok(());
        }
        *outputs = None;
        let files = || self.git.tree_id(&plan.path).ok();
        let locks = hold_outputs_saying(
            &plan.path,
            Some(&plan.product.outputs),
            &Use::Replace,
            &plan.request.product,
            &files,
            stopped,
        );
        let mut locks = locks.map_err(|error| {
            self.failure(&plan.request.product, &format!("{NOT_STARTED}{error}"))
        })?;
        locks.record = holders::record_build(
            &plan.path,
            &plan.request.product,
            &plan.product.outputs,
            &Use::Replace,
        );
        *outputs = Some(locks);
        Ok(())
    }

    /// A build blocked by a reader used to make room twice. It gave up its first
    /// reservation as soon as it tried to write, after it could already have waited
    /// for disk space or discarded caches. Check for contention before that first
    /// admission. Keep no lock across cleanup, and let `writer` check again for
    /// readers that arrived meanwhile and report any lock error after cleanup.
    pub(super) fn prepare_writer(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
        prepared: &mut Option<PreparedBuild>,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Option<OutputLocks>, BuildResult> {
        if self.tracks_compiled_outputs(plan)
            && matches!(self.try_writer(&plan.path, &plan.product.outputs), Ok(None))
        {
            guard.stand_aside();
            self.wait_for_turn(plan, guard, stopped)?;
        }
        *prepared = self.prepare_or_defer(plan, guard, stopped)?;
        self.writer(plan, guard, prepared, stopped)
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
            let taken = self.try_plan(plan, guard);
            if let Some(locks) = taken.map_err(|error| failed(&error))? {
                // A build that went first may have ended since `prepare_space` looked.
                if self.made_while_aside(plan, guard) {
                    return Err(BuildResult::Current);
                }
                return Ok(Some(locks));
            }
            *prepared = None;
            guard.stand_aside();
            self.wait_for_turn(plan, guard, stopped)?;
            *prepared = self.prepare_or_defer(plan, guard, stopped)?;
        }
    }

    /// Waits until the flight of `guard`, which stands aside, can try claiming its outputs again.
    /// The error is the build's result when it is not to run: a failure once `stopped`, or
    /// [`BuildResult::Current`] when a build that went first also made this product. That answer
    /// does not wait for the commands that read the outputs.
    pub(super) fn wait_for_turn(
        &self,
        plan: &Plan,
        guard: &FlightGuard<'_>,
        stopped: &dyn Fn() -> bool,
    ) -> Result<(), BuildResult> {
        let files = || self.git.tree_id(&plan.path).ok();
        let mut readers = None;
        let mut build = None;
        while !stopped() {
            if self.made_while_aside(plan, guard) {
                return Err(BuildResult::Current);
            }
            let waiting_on_build = match guard.take_turn(plan) {
                Turn::Ours => return Ok(()),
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
                                Use::build(&plan.path, &plan.product.outputs),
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
        Err(self.stopped_waiting(plan, Some("published products")))
    }

    /// Whether another tree has the programs of `plan`, which this tree then takes.
    fn made_in_another_tree(&self, plan: &Plan, guard: &FlightGuard<'_>) -> bool {
        let held = lock(&self.state).held_elsewhere(plan);
        held && self.shares_programs(plan, Some(&guard.key()))
    }

    /// Whether a build that went first while the flight of `guard` stood aside made the product
    /// of `plan`. `Self::build` asks the same after it waits for another build's outputs, but a
    /// build that has a flight of its own is past that. It used to take the outputs, a build
    /// slot, disk space and cores for a command that had nothing left to compile. The tree is
    /// read only after another build has succeeded there.
    ///
    /// Another tree may also have built the same programs meanwhile. This build used to look for
    /// them only before it queued, and then compiled the same inputs a second time.
    pub(super) fn made_while_aside(&self, plan: &Plan, guard: &FlightGuard<'_>) -> bool {
        let passed = guard.flight.take_passed();
        plan.measurement.is_none()
            && (passed && (self.is_current(plan) || self.covered_by_other_product(plan))
                || self.made_in_another_tree(plan, guard))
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
        let locks = Use::build(path, outputs).locks(outputs);
        whole().unwrap_or(false) && locks.keys().all(|s| free(s).unwrap_or(false))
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
