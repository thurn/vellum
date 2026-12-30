//! The build products a check's command holds while it runs.

use std::cell::Cell;
use std::fs::File;
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use ignite_core::traits::Yields;

use super::OpenTree;
use super::products::Access;
use crate::build::{OutputLocks, Use, hold_outputs_saying, holders, programs, repair, try_outputs};
use crate::server::Context;

pub(crate) struct Products {
    hold: Mutex<Hold>,
    _cleanup: File,
    _programs: programs::Entered,
}

/// The output directories a command holds, and the record that says so.
pub(crate) struct Hold {
    // Dropped first, so that no record outlives the locks it describes.
    record: Option<holders::Holding>,
    /// `None` when the command holds nothing a build could wait for.
    held: Option<HeldOutputs>,
    outputs: Option<OutputLocks>,
}

/// Whether the command still holds crates that builds could add to once its tests run.
pub(super) fn holds_crates(hold: &Mutex<Hold>) -> bool {
    let hold = hold.lock().unwrap_or_else(PoisonError::into_inner);
    let how = hold.held.as_ref().map(|held| &held.how);
    matches!(how, Some(Use::Cargo(_) | Use::ReplaceBut(_)))
}

/// Lets builds of other products add to the crates the command shares, because its Cargo has
/// ended and it only runs test programs from here on. Nothing may delete a crate or replace a
/// program until the command ends.
pub(super) fn tests_started(hold: &Mutex<Hold>) {
    let mut hold = hold.lock().unwrap_or_else(PoisonError::into_inner);
    let hold = &mut *hold;
    let (Some(uses), Some(outputs)) = (&mut hold.held, &mut hold.outputs) else {
        return;
    };
    let next = match &uses.how {
        Use::Cargo(crates) => {
            outputs.let_builds_add(crates);
            Use::Kept(crates.clone())
        }
        Use::ReplaceBut(crates) => {
            outputs.let_builds_add(crates);
            Use::KeptReplace(crates.clone())
        }
        _ => return,
    };
    uses.how = next;
    if let Some(record) = &mut hold.record {
        record.update(&uses.directories, &uses.how);
    }
}

/// The shared crates that [`tests_started`] lets builds add to now.
fn lent_crates(hold: &Mutex<Hold>) -> Option<Vec<String>> {
    let hold = hold.lock().unwrap_or_else(PoisonError::into_inner);
    match &hold.held.as_ref()?.how {
        Use::Kept(crates) | Use::KeptReplace(crates) => Some(crates.clone()),
        _ => None,
    }
}

/// Undoes [`tests_started`] with `again`, the locks of the crates.
fn crates_back(hold: &Mutex<Hold>, again: OutputLocks) {
    let mut hold = hold.lock().unwrap_or_else(PoisonError::into_inner);
    let hold = &mut *hold;
    let (Some(uses), Some(outputs)) = (&mut hold.held, &mut hold.outputs) else {
        return;
    };
    uses.how = match &uses.how {
        Use::Kept(crates) => Use::Cargo(crates.clone()),
        Use::KeptReplace(crates) => Use::ReplaceBut(crates.clone()),
        _ => return,
    };
    outputs.join(again);
    if let Some(record) = &mut hold.record {
        record.update(&uses.directories, &uses.how);
    }
}

/// The variable that names a file in which a command of a family that compiles in its adapter
/// may write each of the family's `adapter_outputs` that it has finished with, one on a line.
/// The command must not use that directory again. Only a family that declares its outputs is
/// given the variable.
///
/// Such a command used to keep every output until it ended. Overnight from December 29, 2026
/// Pacific, checks that lint in one directory and then test in another kept a lint build of the
/// same landing waiting until their last test ended, for 61 to 97 s in each of four landings.
pub(crate) const DONE_ENV: &str = "IGNITE_OUTPUTS_DONE";

/// Whether the command holds a directory that it could give back before it ends.
pub(super) fn may_give_back(hold: &Mutex<Hold>) -> bool {
    let hold = hold.lock().unwrap_or_else(PoisonError::into_inner);
    (hold.held.as_ref()).is_some_and(|held| !held.gives_back.is_empty())
}

/// Gives back each directory whose every use has ended, as the file `done` says. A directory
/// that overlaps an output still in use, or one that a needed product made, stays held.
pub(super) fn give_back(hold: &Mutex<Hold>, done: &Path) {
    let Ok(text) = std::fs::read_to_string(done) else {
        return;
    };
    // The command may be halfway through writing the last line.
    let done: Vec<&str> = text
        .split_inclusive('\n')
        .filter_map(|line| line.strip_suffix('\n'))
        .map(str::trim_end)
        .collect();
    let mut hold = hold.lock().unwrap_or_else(PoisonError::into_inner);
    let hold = &mut *hold;
    let (Some(uses), Some(outputs)) = (&mut hold.held, &mut hold.outputs) else {
        return;
    };
    let finished = |dir: &String| {
        let mut own = uses.gives_back.iter().filter(|(own, _)| own == dir);
        own.any(|(_, users)| users.iter().all(|user| done.contains(&user.as_str())))
    };
    let (gone, kept): (Vec<_>, Vec<_>) = uses.directories.iter().cloned().partition(finished);
    if gone.is_empty() {
        return;
    }
    outputs.keep_only(&kept, &uses.how);
    uses.directories = kept;
    uses.given_back.extend(gone);
    if let Some(record) = &mut hold.record {
        record.update(&uses.directories, &uses.how);
    }
}

/// Undoes [`tests_started`], after the builds that add to the crates have ended.
fn hold_crates_again(
    hold: &Mutex<Hold>,
    tree: &Path,
    family: &str,
    stopped: &dyn Fn() -> bool,
) -> io::Result<()> {
    if let Some(crates) = lent_crates(hold) {
        let how = Use::Read;
        let again = hold_outputs_saying(tree, Some(&crates), &how, family, &|| None, stopped)?;
        crates_back(hold, again);
    }
    Ok(())
}

/// Lets builds of other products add to the crates a Cargo command shares while it waits for
/// cores. Its Cargo has not started, so it uses nothing there yet. On December 29, 2026 the
/// client's build waited 332 s for an engine test command that had itself waited 311 s for
/// cores. The command keeps its product's own directories and keeps the crates from deletion.
pub(crate) struct Queued<'a> {
    pub(super) hold: &'a Mutex<Hold>,
    tree: &'a Path,
    family: &'a str,
    stop: Option<super::execute::Stop<'a>>,
    /// The crates are lent, so the command has not started.
    lent: Cell<bool>,
    /// A build that ran meanwhile ended partway and left damaged crates.
    damaged: Cell<bool>,
}

impl Queued<'_> {
    /// Whether the command never started, because it could not have its crates back or was
    /// stopped first. It then left nothing unfinished in its directories.
    pub(crate) fn never_started(&self) -> bool {
        self.lent.get()
    }

    /// Whether the command has to be prepared again, once damaged crates have been cleared.
    pub(crate) fn damaged(&self) -> bool {
        self.damaged.get()
    }

    /// Whether the crates are held again and fit for Cargo.
    fn ready(&self) -> bool {
        let suspect = (self.hold.lock().unwrap_or_else(PoisonError::into_inner))
            .held
            .as_ref()
            .is_some_and(|held| {
                let mut directories = held.directories.iter();
                directories.any(|dir| repair::is_suspect(&self.tree.join(dir)))
            });
        self.damaged.set(suspect);
        self.lent.set(suspect);
        !suspect
    }
}

impl Yields for Queued<'_> {
    fn give_up(&self) {
        if holds_crates(self.hold) {
            tests_started(self.hold);
            self.lent.set(true);
        }
    }

    fn take_back(&self) -> bool {
        if !self.lent.get() {
            return true;
        }
        if let Some(crates) = lent_crates(self.hold) {
            // An error is met again, and reported, by `wait_for_turn`.
            let Ok(Some(again)) = try_outputs(self.tree, Some(&crates), &Use::Read) else {
                return false;
            };
            crates_back(self.hold, again);
        }
        self.ready()
    }

    fn wait_for_turn(&self) -> bool {
        let gone = crate::steps::leave::canceller();
        let stopped = || super::execute::stopped(self.stop) || gone();
        match hold_crates_again(self.hold, self.tree, self.family, &stopped) {
            Ok(()) => self.ready(),
            Err(error) => {
                eprintln!("ignite: {} cannot run Cargo: {error}", self.family);
                false
            }
        }
    }
}

/// The output directories a command holds.
struct HeldOutputs {
    directories: Vec<String>,
    how: Use,
    /// Whether it holds the whole tree alone.
    alone: bool,
    /// The directories it may give back, as [`Access::Write`] says.
    gives_back: Vec<(String, Vec<String>)>,
    /// Those it gave back, which are no longer in `directories`.
    given_back: Vec<String>,
}

/// What a run may do about a damaged build in the directories its Cargo command uses.
pub(super) struct Repairs<'a> {
    /// Whether a damaged build was cleared and run again: that happens once.
    pub(super) done: bool,
    pub(super) products: Option<&'a mut Products>,
    pub(super) stop: Option<super::execute::Stop<'a>>,
}

impl Repairs<'_> {
    /// The hold of the command about to run, for its wait for cores and [`tests_started`].
    pub(super) fn queued<'b>(&'b self, tree: &'b OpenTree, family: &'b str) -> Option<Queued<'b>> {
        let products = self.products.as_deref()?;
        Some(products.queued(&tree.path, family, self.stop))
    }

    /// Before Cargo runs once more for the same products: waits for a build that adds to their
    /// crates, or that uses a directory which the last command gave back. Cargo would wait for
    /// it too, but with cores in hand. `false` when stopped.
    pub(super) fn ready_for_cargo(&mut self, tree: &OpenTree, family: &str) -> bool {
        let Some(products) = &mut self.products else {
            return true;
        };
        let stopped = || super::execute::stopped(self.stop) || crate::steps::stop_requested();
        let held = products
            .hold_crates_again(&tree.path, family, &stopped)
            .and_then(|()| products.hold_given_back(&tree.path, family, &stopped));
        if let Err(error) = &held {
            eprintln!("ignite: {family} cannot run Cargo again: {error}");
        }
        held.is_ok()
    }

    /// Whether damaged crates that the last command's `output` names may be cleared: it still
    /// holds every directory they could be in, or does again after waiting for the build that
    /// uses one it gave back. An ordinary failure does not wait, and has nothing to clear.
    pub(super) fn may_repair(&mut self, tree: &OpenTree, family: &str, output: &Path) -> bool {
        let gave_back = self.products.as_mut().is_some_and(|products| {
            let held = products.hold().held.as_ref();
            held.is_some_and(|held| !held.given_back.is_empty())
        });
        let damaged = || {
            let text = std::fs::read_to_string(output).unwrap_or_default();
            repair::compile_failure(&text).is_some_and(|failure| failure.damaged)
        };
        !gave_back || (damaged() && self.ready_for_cargo(tree, family))
    }

    /// Makes sure that no other command reads the directories, so that damaged crates there may
    /// be deleted. `false` when the run was stopped while it waited for one that does.
    pub(super) fn may_clear(&mut self, ctx: &Context, tree: &OpenTree, family: &str) -> bool {
        let Some(products) = &mut self.products else {
            return true;
        };
        let stopped = || super::execute::stopped(self.stop) || crate::steps::stop_requested();
        let files = || ctx.git.tree_id(&tree.path).ok();
        let held = products.hold_alone(&tree.path, family, &files, &stopped);
        if let Err(error) = &held {
            eprintln!("ignite: {family} cannot clear a damaged build: {error}");
        }
        held.is_ok()
    }
}

impl Products {
    fn hold(&mut self) -> &mut Hold {
        self.hold.get_mut().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(test)]
    pub(crate) fn tests_started(&self) {
        tests_started(&self.hold);
    }

    fn queued<'a>(
        &'a self,
        tree: &'a Path,
        family: &'a str,
        stop: Option<super::execute::Stop<'a>>,
    ) -> Queued<'a> {
        Queued {
            hold: &self.hold,
            tree,
            family,
            stop,
            lent: Cell::new(false),
            damaged: Cell::new(false),
        }
    }

    #[cfg(test)]
    pub(crate) fn give_back(&self, done: &Path) {
        give_back(&self.hold, done);
    }

    #[cfg(test)]
    pub(crate) fn queued_for_test<'a>(&'a self, tree: &'a Path, family: &'a str) -> Queued<'a> {
        self.queued(tree, family, None)
    }

    /// Undoes [`tests_started`], after the builds that add to the crates have ended.
    pub(crate) fn hold_crates_again(
        &mut self,
        tree: &Path,
        family: &str,
        stopped: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        hold_crates_again(&self.hold, tree, family, stopped)
    }

    /// Holds every directory that the command before gave back, for another command of the same
    /// checks. It gives up the rest before it waits, so that two commands that ask at once
    /// cannot wait for each other. A stopped wait leaves nothing held.
    pub(crate) fn hold_given_back(
        &mut self,
        tree: &Path,
        family: &str,
        stopped: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        let hold = self.hold();
        let Some(uses) = (hold.held.as_mut()).filter(|uses| !uses.given_back.is_empty()) else {
            return Ok(());
        };
        if let Some(record) = &mut hold.record {
            record.update(&[], &uses.how);
        }
        hold.outputs = None;
        let mut all = uses.directories.clone();
        all.extend(uses.given_back.iter().cloned());
        let again = hold_outputs_saying(tree, Some(&all), &uses.how, family, &|| None, stopped)?;
        hold.outputs = Some(again);
        uses.directories = all;
        uses.given_back.clear();
        if let Some(record) = &mut hold.record {
            record.update(&uses.directories, &uses.how);
        }
        Ok(())
    }

    /// Makes a Cargo command that shares a directory of compiled crates hold it alone, so that
    /// it may delete damaged crates there. It gives up what it holds first, so two commands that
    /// ask at once cannot wait for each other.
    pub(crate) fn hold_alone(
        &mut self,
        tree: &Path,
        family: &str,
        files: &dyn Fn() -> Option<String>,
        stopped: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        let hold = self.hold();
        let Some(uses) = &mut hold.held else {
            return Ok(());
        };
        if matches!(uses.how, Use::Read | Use::ReadKept(_) | Use::Replace) {
            return Ok(());
        }
        uses.how = Use::Replace;
        let all = uses.directories.clone();
        hold.record = None;
        hold.outputs = None;
        let how = Use::Replace;
        hold.outputs = Some(hold_outputs_saying(
            tree,
            Some(&all),
            &how,
            family,
            files,
            stopped,
        )?);
        self.record(tree, family, files);
        Ok(())
    }

    /// Records the command as the holder of these products for `family`, so that a build of
    /// the same session that waits for them can name it. `files` gives the tree's files now.
    pub(super) fn record(
        &mut self,
        tree: &Path,
        family: &str,
        files: impl FnOnce() -> Option<String>,
    ) {
        let hold = self.hold();
        // A command that holds no directory still keeps a cleanup of the tree waiting.
        let (directories, how, alone) = hold
            .held
            .as_ref()
            .map_or((&[][..], &Use::Read, false), |held| {
                (held.directories.as_slice(), &held.how, held.alone)
            });
        hold.record = holders::record(tree, family, directories, how, alone, files);
    }
}

/// What [`hold_access`] took.
struct Taken {
    outputs: Option<OutputLocks>,
    snapshots: Vec<programs::Snapshot>,
    held: Option<HeldOutputs>,
}

/// A published snapshot lives outside the build directories. Only live inputs
/// need the tree's product lock, including any program without a snapshot.
fn hold_access(
    tree: &Path,
    needs: &[String],
    access: &Access,
    files: &dyn Fn() -> Option<String>,
    stopped: &dyn Fn() -> bool,
    current: &dyn Fn() -> bool,
) -> io::Result<Taken> {
    let mut snapshots = Vec::new();
    let mut held = None;
    let mut acquire = |directories: Option<&[String]>, how: Use| {
        let product = if needs.is_empty() {
            "check".to_owned()
        } else {
            needs.join(", ")
        };
        let locks = hold_outputs_saying(tree, directories, &how, &product, files, stopped)?;
        let all = directories.unwrap_or_default();
        held = Some(HeldOutputs {
            directories: all.to_vec(),
            how,
            alone: directories.is_none(),
            gives_back: Vec::new(),
            given_back: Vec::new(),
        });
        Ok::<_, io::Error>(Some(locks))
    };
    let outputs = match access {
        Access::Other => None,
        Access::Read {
            directories,
            crates,
            programs: copied,
        } => {
            let mut read = directories.clone();
            for (product, live) in copied {
                match programs::hold(tree, product)? {
                    Some(snapshot) => snapshots.push(snapshot),
                    None => read.extend(live.iter().cloned()),
                }
            }
            if read.is_empty() && !snapshots.is_empty() && snapshots.len() == copied.len() {
                None
            } else {
                let how = if crates.is_empty() {
                    Use::Read
                } else {
                    Use::ReadKept(crates.clone())
                };
                acquire(Some(&read), how)?
            }
        }
        Access::Cargo {
            directories,
            crates,
            programs: copied,
        } => {
            for product in copied {
                if let Some(snapshot) = programs::hold(tree, product)? {
                    snapshots.push(snapshot);
                }
            }
            let mut locks = None;
            if !crates.is_empty() {
                // A landing runs on fixed inputs. In an editable tree, an edit while
                // queued for cores could make Cargo replace a live reader's program.
                let landing = crate::steps::current().is_some_and(|activity| {
                    matches!(activity.kind(), crate::steps::Kind::Verb(verb) if verb == "land")
                });
                let how = if landing {
                    Use::Cargo(crates.clone())
                } else {
                    Use::ReplaceBut(crates.clone())
                };
                locks = acquire(Some(directories), how)?;
                // Asked while the locks keep every build out, so the answer stands.
                if !current() {
                    locks = None;
                }
            }
            match locks {
                Some(locks) => Some(locks),
                None => acquire(Some(directories), Use::Replace)?,
            }
        }
        Access::Write {
            directories,
            programs: copied,
            ..
        } => {
            for product in copied {
                if let Some(snapshot) = programs::hold(tree, product)? {
                    snapshots.push(snapshot);
                }
            }
            acquire(directories.as_deref(), Use::Replace)?
        }
    };
    if let (Some(held), Access::Write { gives_back, .. }) = (&mut held, access) {
        held.gives_back.clone_from(gives_back);
    }
    Ok(Taken {
        outputs,
        snapshots,
        held,
    })
}

// `current` says whether every product is built from the tree's files as they are now.
// A check obtains its products before taking a shared tree lock. If a cleanup
// invalidated that promise in the meantime, ask again while the check can still build.
#[allow(clippy::too_many_arguments)]
pub(super) fn hold_build_products<E>(
    tree: &Path,
    needs: &[String],
    access: &Access,
    files: &dyn Fn() -> Option<String>,
    stopped: &dyn Fn() -> bool,
    current: &dyn Fn() -> bool,
    mut prepare: impl FnMut() -> std::result::Result<(), E>,
    failure: impl Fn(io::Error) -> E,
) -> std::result::Result<Option<Products>, E> {
    if (needs.is_empty() && *access == Access::Other) || !tree.is_dir() {
        prepare()?;
        return Ok(None);
    }
    let lock = crate::trees::command_lock(tree).map_err(&failure)?;
    let mut generation = lock.metadata().map_err(&failure)?.len();
    for _ in 0..3 {
        prepare()?;
        let taken = hold_access(tree, needs, access, files, stopped, current).map_err(&failure)?;
        lock.lock_shared().map_err(&failure)?;
        let current = lock.metadata().map_err(&failure)?.len();
        if current == generation {
            return Ok(Some(Products {
                hold: Mutex::new(Hold {
                    record: None,
                    held: taken.held,
                    outputs: taken.outputs,
                }),
                _cleanup: lock,
                _programs: programs::enter(taken.snapshots),
            }));
        }
        generation = current;
        lock.unlock().map_err(&failure)?;
    }
    Err(failure(io::Error::other(
        "build outputs were cleared during each attempt to prepare this check",
    )))
}

#[test]
fn hold_build_products_separates_consumers_compilers_and_environment_only_checks() {
    let root = ignite_core::test_files::temp_dir()
        .join(format!("check-output-lock-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let hold = |access: &Access| {
        let needs = ["product".to_owned()];
        let no = || false;
        hold_build_products(&root, &needs, access, &|| None, &no, &no, || Ok(()), |e| e)
            .unwrap()
            .unwrap()
    };
    let probe = crate::build::product_lock(&root).unwrap();
    let blocked = |result| matches!(result, Err(std::fs::TryLockError::WouldBlock));
    let read = || Access::Read {
        directories: vec!["out".to_owned()],
        crates: Vec::new(),
        programs: Vec::new(),
    };
    let reader = hold(&read());
    let reader_too = hold(&read());
    assert!(blocked(probe.try_lock()));
    drop((reader, reader_too));
    let compiler = hold(&Access::Write {
        directories: None,
        gives_back: Vec::new(),
        programs: Vec::new(),
    });
    assert!(blocked(probe.try_lock_shared()));
    let _environment = hold(&Access::Other);
    drop(compiler);
    probe.try_lock().unwrap();
}

/// Use the same access path as a check, including fallback when a copy is absent.
#[cfg(test)]
pub(crate) fn program_reader(root: &Path, name: &str) -> impl Sized + use<> {
    let access = Access::Read {
        directories: Vec::new(),
        crates: Vec::new(),
        programs: vec![(name.to_owned(), vec!["target".to_owned()])],
    };
    held_for_test(root, name, &access, true)
}

/// What a check of family `name` that runs Cargo in `crates` and `own` holds while it runs.
#[cfg(test)]
pub(crate) fn cargo_runner(root: &Path, name: &str, own: &str, current: bool) -> Products {
    let access = Access::Cargo {
        directories: vec!["units".to_owned(), own.to_owned()],
        crates: vec!["units".to_owned()],
        programs: Vec::new(),
    };
    held_for_test(root, name, &access, current)
}

#[test]
fn cargo_access_holds_published_program_snapshots() {
    let root = ignite_core::test_files::temp_dir().join("check-cargo-programs");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(programs::directory(&root));
    std::fs::create_dir_all(root.join("target")).unwrap();
    let exe = format!("target/tool{}", std::env::consts::EXE_SUFFIX);
    let live = root.join(&exe);
    std::fs::write(&live, "old").unwrap();
    let hash: ignite_core::ids::InputHash = "ab".repeat(32).parse().unwrap();
    programs::publish(&root, "tool", &hash, &["target/tool".to_owned()], true).unwrap();
    // Simulate a newer build leaving different bytes in the live directory. A linker writes a new
    // file, and on Linux the snapshot can be a hard link to the old one.
    std::fs::remove_file(&live).unwrap();
    std::fs::write(&live, "new").unwrap();

    // A shared snapshot leaves no copy of the program in the tree.
    std::fs::remove_file(&live).unwrap();

    let cargo = Access::Cargo {
        directories: vec!["target".to_owned()],
        crates: Vec::new(),
        programs: vec!["tool".to_owned()],
    };
    let adapter = Access::Write {
        directories: None,
        gives_back: Vec::new(),
        programs: vec!["tool".to_owned()],
    };
    for access in [cargo, adapter] {
        let held = held_for_test(&root, "tool", &access, true);
        let (var, paths) = programs::variable().expect("IGNITE_PROGRAMS should be set");
        assert_eq!(var, "IGNITE_PROGRAMS");
        let snapshot = std::env::split_paths(&paths).next().unwrap();
        assert_eq!(std::fs::read_to_string(snapshot.join(&exe)).unwrap(), "old");
        drop(held);
    }
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(programs::directory(&root));
}

/// What a check that compiles in its adapter, in `units` and then in `own`, holds while it runs.
#[cfg(test)]
pub(crate) fn adapter(root: &Path, name: &str, own: &str) -> Products {
    let directories = vec!["units".to_owned(), own.to_owned()];
    let access = Access::Write {
        gives_back: (directories.iter())
            .map(|dir| (dir.clone(), vec![dir.clone()]))
            .collect(),
        directories: Some(directories),
        programs: Vec::new(),
    };
    held_for_test(root, name, &access, true)
}

/// An [`adapter`] of a verb, held on a thread of its own until this is dropped.
#[cfg(test)]
pub(crate) struct RunningAdapter {
    ends: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[cfg(test)]
impl RunningAdapter {
    pub(crate) fn start(
        root: &Path,
        name: &'static str,
        own: &'static str,
        verb: std::sync::Arc<crate::steps::Activity>,
    ) -> Self {
        let root = root.to_owned();
        let (ends, ended) = std::sync::mpsc::channel::<()>();
        let (holds, held) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            let _entered = verb.enter();
            let _products = adapter(&root, name, own);
            holds.send(()).unwrap();
            // Fails once the sender is dropped.
            let _ = ended.recv();
        });
        held.recv().unwrap();
        Self {
            ends: Some(ends),
            thread: Some(thread),
        }
    }
}

#[cfg(test)]
impl Drop for RunningAdapter {
    fn drop(&mut self) {
        self.ends.take();
        let _ = self.thread.take().map(std::thread::JoinHandle::join);
    }
}

#[cfg(test)]
fn held_for_test(root: &Path, name: &str, access: &Access, current: bool) -> Products {
    let mut products = hold_build_products(
        root,
        &[name.to_owned()],
        access,
        &|| None,
        &|| false,
        &|| current,
        || Ok(()),
        |e| e,
    )
    .unwrap()
    .unwrap();
    products.record(root, name, || None);
    products
}
