//! Snapshots of the programs a build product publishes, which checks run instead of the files in
//! the live output directory.
//!
//! Products that compile the same workspace write one output directory. A check that ran a
//! program there kept every build of that directory waiting until it ended, though most of those
//! builds replaced nothing the check read: on December 24, 2026, landings lost about 13 hours a
//! day to that wait. A product that lists its `programs` is copied into a snapshot when its build
//! ends, and a command that needs the product holds the snapshot instead of the directory.
//!
//! The snapshots of a tree are in a directory beside it, one for each build:
//! `.<tree>.programs/<product>/<input hash>-<n>/`, with every file at its path in the tree. The
//! file `latest` in the product's directory names the newest one, and exists only while the
//! tree's last build of the product succeeded. A command holds a shared lock on the snapshot's
//! `in-use` file. One lock file for the tree orders the steps that make, choose and delete
//! snapshots, so that a command never takes hold of a snapshot being deleted.
//!
//! The file `previous` names the snapshots that were newest before, one on each line and the latest
//! first, at most [`EARLIER`] of them and one for each input hash. A landing whose check fails can
//! run that check at its base in the same tree and then gate the unchanged change again. Building
//! the base used to delete the change's programs, so on December 26, 2026, one landing compiled the
//! scenario runner twice for the same inputs. A request whose input hash matches an earlier
//! snapshot makes it the newest again without a build. A request for one program does not move the
//! other's snapshots, so each program returns by its own inputs. Only a snapshot whose inputs still
//! had its hash when its build ended is kept for this, which its file `verified` says: an edit
//! during a build can put newer code under an older hash. Any other snapshot that
//! nothing holds is deleted when a newer one is published or its last holder lets go.
//!
//! Deleting any output directory of a tree to make disk room forgets every build recorded there,
//! but leaves the snapshots. A landing then takes the newest one again when its inputs match. On
//! December 29, 2026, a landing spent 6 minutes after such cleanups on building the scenario
//! runner again for the commit it had already built it for.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use ignite_core::ids::InputHash;
use ignite_core::manifest::ProgramScope;
use ignite_core::protocol::Class;
use ignite_os::Native;
use ignite_os::clones::Clones as _;

mod installed;

use super::Plan;
use super::growth::FlightKey;

/// The environment variable that lists the snapshots a check's command holds, separated as in
/// `PATH`. The command runs `<snapshot>/<the program's path in the tree>`.
pub(crate) const PROGRAMS_ENV: &str = "IGNITE_PROGRAMS";

const LATEST: &str = "latest";
const PREVIOUS: &str = "previous";
const IN_USE: &str = "in-use";
const VERIFIED: &str = "verified";
/// The snapshots of earlier inputs that a product keeps beside its newest one: enough for a
/// change and its base, before and after the tip advances.
const EARLIER: usize = 3;

fn beside(tree: &Path, suffix: &str) -> PathBuf {
    let name = tree.file_name().unwrap_or_default().to_string_lossy();
    tree.with_file_name(format!(".{name}.programs{suffix}"))
}

/// The directory that holds the snapshots of `tree`.
pub(crate) fn directory(tree: &Path) -> PathBuf {
    beside(tree, "")
}

fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
}

/// Held while snapshots of `tree` are made, taken hold of or deleted. It is never deleted, so
/// that everyone locks one file.
fn ordered(tree: &Path) -> io::Result<File> {
    let file = open(&beside(tree, ".lock"))?;
    file.lock()?;
    Ok(file)
}

fn absent_is_ok(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// The snapshot that `pointer` ([`LATEST`] or [`PREVIOUS`]) names in `product`.
fn named(product: &Path, pointer: &str) -> io::Result<Option<String>> {
    match fs::read_to_string(product.join(pointer)) {
        Ok(name) => Ok(Some(name)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Copies one program. A clone shares its blocks with the live file until one of them is
/// written. Where the file system cannot clone, Linux gets a hard link: Cargo and the linkers
/// used there replace a program by writing a new file, so the old bytes stay under the link.
/// Elsewhere the file is copied. The time is kept, because adapters tell builds apart by it.
pub(super) fn copy(from: &Path, to: &Path, clones: bool) -> io::Result<()> {
    if clones && !cfg!(windows) {
        return Native.clone_tree(from, to);
    }
    if cfg!(target_os = "linux") && fs::hard_link(from, to).is_ok() {
        return Ok(());
    }
    fs::copy(from, to)?;
    let modified = fs::metadata(from)?.modified()?;
    OpenOptions::new()
        .write(true)
        .open(to)?
        .set_modified(modified)
}

/// The input hash in a snapshot's name.
fn hash_in(name: &str) -> Option<&str> {
    name.rsplit_once('-').map(|(hash, _)| hash)
}

/// The earlier snapshots of `product`, the latest first.
fn earlier(product: &Path) -> io::Result<Vec<String>> {
    let names = named(product, PREVIOUS)?.unwrap_or_default();
    Ok(names.lines().map(str::to_owned).collect())
}

fn keep_earlier(product: &Path, names: &[String]) -> io::Result<()> {
    fs::write(product.join(PREVIOUS), names.join("\n"))
}

/// Leaves `product` without a newest snapshot, and keeps the one it had as the latest earlier
/// one if its inputs were verified. The caller holds [`ordered`].
fn set_aside(product: &Path) -> io::Result<()> {
    if let Some(name) = named(product, LATEST)?
        && product.join(&name).join(VERIFIED).exists()
    {
        let mut names = earlier(product)?;
        names.retain(|other| hash_in(other) != hash_in(&name));
        names.insert(0, name);
        names.truncate(EARLIER);
        keep_earlier(product, &names)?;
    }
    absent_is_ok(fs::remove_file(product.join(LATEST)))
}

/// Deletes the snapshots in `product` that nothing holds, except the newest and the earlier
/// ones. The caller holds [`ordered`].
fn sweep(product: &Path) -> io::Result<()> {
    let mut kept = earlier(product)?;
    kept.extend(named(product, LATEST)?);
    let entries = match fs::read_dir(product) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir()
            || kept.iter().any(|name| entry.file_name() == name.as_str())
        {
            continue;
        }
        // A snapshot without the file was never finished, so nothing holds it.
        let held = match File::open(entry.path().join(IN_USE)) {
            Ok(file) => file.try_lock().is_err(),
            Err(error) => error.kind() != io::ErrorKind::NotFound,
        };
        if !held {
            absent_is_ok(fs::remove_dir_all(entry.path()))?;
        }
    }
    Ok(())
}

/// Makes a snapshot of `programs` in `tree` the newest of `product`. `verified` says that the
/// tree's inputs still have `hash` now that the build has ended.
pub(crate) fn publish(
    tree: &Path,
    product: &str,
    hash: &InputHash,
    programs: &[String],
    verified: bool,
) -> io::Result<()> {
    let _ordered = ordered(tree)?;
    let all = directory(tree).join(product);
    fs::create_dir_all(&all)?;
    let clones = Native.copies_are_clones(&all.join(LATEST));
    publish_from(&all, tree, hash, programs, verified, |from, to| {
        copy(from, to, clones)
    })?;
    sweep(&all)
}

/// The caller holds the destination's snapshot lock. The newest pointer is set only when
/// every program is in the new snapshot.
fn publish_from(
    all: &Path,
    source: &Path,
    hash: &InputHash,
    programs: &[String],
    verified: bool,
    copy_program: impl Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    set_aside(all)?;
    let name = (0..=u32::MAX)
        .map(|n| format!("{hash}-{n}"))
        .find(|name| !all.join(name).exists())
        .unwrap_or_default();
    let snapshot = all.join(&name);
    let made = (|| {
        for program in programs {
            let program = format!("{program}{}", std::env::consts::EXE_SUFFIX);
            let to = snapshot.join(&program);
            fs::create_dir_all(to.parent().unwrap_or(&snapshot))?;
            copy_program(&source.join(&program), &to)?;
        }
        File::create(snapshot.join(IN_USE))?;
        if verified {
            File::create(snapshot.join(VERIFIED))?;
        }
        fs::write(all.join(LATEST), &name)
    })();
    if made.is_err() {
        let _ = fs::remove_file(all.join(LATEST));
        let _ = fs::remove_dir_all(&snapshot);
    }
    made
}

/// Leaves `product` without a newest snapshot while it is built again. Commands that hold an
/// older one keep it.
fn retract(tree: &Path, product: &str) -> io::Result<()> {
    let all = directory(tree).join(product);
    if !all.join(LATEST).exists() {
        return Ok(());
    }
    let _ordered = ordered(tree)?;
    set_aside(&all)
}

/// Before the build of `plan` starts. `Err` when an older snapshot could pass for its result.
pub(super) fn before_build(plan: &Plan) -> io::Result<()> {
    if plan.product.programs.is_empty() || plan.measurement.is_some() {
        return Ok(());
    }
    retract(&plan.path, &plan.request.product)
}

/// The earlier snapshot of `product` in `all` that holds every program built at `hash`.
fn earlier_at(all: &Path, hash: &InputHash) -> io::Result<Option<String>> {
    Ok(earlier(all)?.into_iter().find(|name| {
        let snapshot = all.join(name);
        hash_in(name) == Some(hash.as_str())
            && snapshot.join(IN_USE).exists()
            && snapshot.join(VERIFIED).exists()
    }))
}

/// The snapshot of `product` in `all`, newest or earlier, whose inputs were verified at `hash`.
fn verified_at(all: &Path, hash: &InputHash) -> io::Result<Option<String>> {
    match named(all, LATEST)? {
        Some(name)
            if hash_in(&name) == Some(hash.as_str())
                && all.join(&name).join(VERIFIED).is_file() =>
        {
            Ok(Some(name))
        }
        _ => earlier_at(all, hash),
    }
}

/// A hold on one snapshot, which keeps it from being deleted.
pub(crate) struct Snapshot {
    path: PathBuf,
    tree: PathBuf,
    lock: Option<File>,
}

/// Holds the newest snapshot of `product`, or returns `None` when it has none.
pub(crate) fn hold(tree: &Path, product: &str) -> io::Result<Option<Snapshot>> {
    let _ordered = ordered(tree)?;
    let all = directory(tree).join(product);
    let Some(name) = named(&all, LATEST)? else {
        return Ok(None);
    };
    pin(tree, all.join(name))
}

fn pin(tree: &Path, path: PathBuf) -> io::Result<Option<Snapshot>> {
    let lock = match File::open(path.join(IN_USE)) {
        Ok(lock) => lock,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    lock.lock_shared()?;
    Ok(Some(Snapshot {
        path,
        tree: tree.to_owned(),
        lock: Some(lock),
    }))
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        drop(self.lock.take());
        let swept = ordered(&self.tree).and_then(|_ordered| {
            let product = self.path.parent().unwrap_or(&self.path);
            sweep(product)
        });
        if let Err(error) = swept {
            eprintln!(
                "ignite: cannot delete old programs beside {}: {error}",
                self.tree.display()
            );
        }
    }
}

thread_local! {
    /// The snapshots held for the commands this thread starts.
    static HELD: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

/// Snapshots held for the commands this thread starts, until it is dropped.
pub(crate) struct Entered {
    _snapshots: Vec<Snapshot>,
    before: Vec<PathBuf>,
    /// Dropping it on another thread would restore the wrong thread's list.
    _this_thread: PhantomData<*const ()>,
}

pub(crate) fn enter(snapshots: Vec<Snapshot>) -> Entered {
    let paths = snapshots.iter().map(|held| held.path.clone()).collect();
    Entered {
        _snapshots: snapshots,
        before: HELD.replace(paths),
        _this_thread: PhantomData,
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        HELD.set(std::mem::take(&mut self.before));
    }
}

/// The variable that tells a command where to find the programs this thread holds for it.
pub(crate) fn variable() -> Option<(String, String)> {
    HELD.with_borrow(|held| {
        let list = std::env::join_paths(held).ok()?;
        (!held.is_empty()).then(|| (PROGRAMS_ENV.to_owned(), list.to_string_lossy().into_owned()))
    })
}

/// The locks a supervisor takes on the snapshots its command was given, so that they outlive a
/// daemon restart. The daemon that starts the supervisor still holds them.
pub(crate) fn share(env: &[(String, String)]) -> Vec<File> {
    env.iter()
        .filter(|(name, _)| name == PROGRAMS_ENV)
        .flat_map(|(_, list)| std::env::split_paths(list).collect::<Vec<_>>())
        .filter_map(|snapshot| {
            let file = File::open(snapshot.join(IN_USE)).ok()?;
            file.lock_shared().ok()?;
            Some(file)
        })
        .collect()
}

/// Cargo can leave a binary from an earlier build in place when a package has no enabled
/// integration tests. Observe the live file on both sides of the command. If a replacement
/// has the same size and timestamp the ordinary program build will check it instead.
pub(super) struct TestProgram {
    plan: Plan,
    path: PathBuf,
    before: Option<(u64, std::time::SystemTime)>,
}

impl TestProgram {
    pub(super) fn key(&self) -> FlightKey {
        (self.plan.request.clone(), self.plan.hash.clone())
    }
}

fn stamp(path: &Path) -> io::Result<Option<(u64, std::time::SystemTime)>> {
    match fs::metadata(path) {
        Ok(file) => Ok(Some((file.len(), file.modified()?))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// A new profile, feature switch or extra target on the standalone command must go
/// through Cargo even if the tests still link a program of the same name.
fn test_binary(build: &str, program: &str, package: &str) -> bool {
    let mut words = build.split_whitespace();
    if words.next() != Some("cargo") || words.next() != Some("build") {
        return false;
    }
    let (mut owner, mut profile, mut binary) = (false, false, false);
    while let Some(word) = words.next() {
        match word {
            "--locked" | "--quiet" | "--lib" => {}
            "-p" | "--package" => owner |= words.next() == Some(package),
            "--profile" if !profile && words.next() == Some("test") => profile = true,
            "--bin"
                if !binary
                    && words.next() == Path::new(program).file_name().and_then(|n| n.to_str()) =>
            {
                binary = true;
            }
            _ => return false,
        }
    }
    owner && profile && binary
}

impl super::BuildManager {
    /// Whether the inputs of `request` still have `hash`.
    fn unchanged(&self, request: &super::Request, hash: &InputHash) -> bool {
        self.plan(&request.tree, &request.product, &request.packages)
            .is_ok_and(|now| now.hash == *hash)
    }

    /// After a successful build, while its output directories are still locked. Commands fall
    /// back to those directories when this fails, so the build stands.
    pub(super) fn copy_built_programs(
        &self,
        tree: &Path,
        request: &super::Request,
        hash: &InputHash,
        programs: &[String],
    ) {
        if programs.is_empty() {
            return;
        }
        let product = &request.product;
        let verified = self.unchanged(request, hash);
        if let Err(error) = publish(tree, product, hash, programs, verified) {
            eprintln!(
                "ignite: checks will read {product} from its output directory in {}, because \
                 its programs could not be copied: {error}",
                tree.display()
            );
        }
    }

    /// Whether the tree holds the programs of `plan`, making an earlier snapshot the newest
    /// again when it was built from the same inputs. It waits for no build and holds its locks
    /// only while it writes a few small files, and an error or a busy tree only means that the
    /// product is built.
    ///
    /// The newest snapshot itself answers when the tree's builds were forgotten after it was
    /// made, but only for a landing, tip or idle check. An agent's own request runs Cargo, whose
    /// outputs its next edit compiles from and may just have been deleted.
    pub(super) fn restores_programs(&self, plan: &Plan) -> bool {
        if plan.product.programs.is_empty() || plan.measurement.is_some() {
            return false;
        }
        let all = directory(&plan.path).join(&plan.request.product);
        let find = match crate::steps::class() {
            Some(Class::Land | Class::Tip | Class::Idle) => verified_at,
            _ => earlier_at,
        };
        // Most requests have no snapshot at their inputs, and they take no lock.
        if !matches!(find(&all, &plan.hash), Ok(Some(_))) {
            return false;
        }
        self.restore_from(plan, &all, find).unwrap_or_else(|error| {
            eprintln!(
                "ignite: cannot use the earlier programs of {} in {}: {error}",
                plan.request.product, plan.request.tree
            );
            false
        })
    }

    /// A landing, tip or idle check may run in a different tree from the build that made its
    /// programs. Reuse the exact build's verified snapshot without copying its Cargo
    /// intermediates. A landing that compares a failure with its base used to build the base's
    /// programs again whenever the comparison before it had run in another tree.
    ///
    /// A tree that has since built other inputs, or failed to, still keeps the snapshot as an
    /// earlier one, so every tree that has asked for the product may have it. An agent's own
    /// build runs Cargo, because its next edit compiles from what that leaves in the tree.
    ///
    /// A landing shares only into a landing tree. In a ticket's tree, the worker's next edit
    /// compiles from what Cargo leaves there, which sharing does not bring.
    ///
    /// `own` is the caller's flight for this build, which stands aside while it asks. Any other
    /// flight of the same request may be writing the tree's programs, and refuses the copy.
    pub(super) fn shares_programs(&self, plan: &Plan, own: Option<&FlightKey>) -> bool {
        if plan.product.program_scope != ProgramScope::Machine
            || plan.measurement.is_some()
            || !match crate::steps::class() {
                Some(Class::Tip | Class::Idle) => true,
                Some(Class::Land) => self.trees.is_landing(&plan.request.tree),
                _ => false,
            }
        {
            return false;
        }
        let request = &plan.request;
        let donors = {
            let state = super::lock(&self.state);
            if state.held.get(request) == Some(&plan.hash) {
                return true;
            }
            let building = state.flights.keys().map(|(other, _)| other);
            (state.held.keys().chain(state.failed.keys()).chain(building))
                .filter(|other| other.tree != request.tree && other.product == request.product)
                .map(|other| other.tree.clone())
                .collect::<BTreeSet<_>>()
        };
        if let Some((product, hash)) = &plan.program_source
            && self
                .share_from(plan, &plan.path, product, hash, own)
                .unwrap_or(false)
        {
            return true;
        }
        donors.iter().any(|tree| {
            self.trees.path(tree).is_some_and(|path| {
                path != plan.path
                    && self
                        .share_from(plan, &path, &request.product, &plan.hash, own)
                        .unwrap_or(false)
            })
        })
    }

    fn share_from(
        &self,
        plan: &Plan,
        donor: &Path,
        product: &str,
        hash: &InputHash,
        own: Option<&FlightKey>,
    ) -> io::Result<bool> {
        let programs = directory(donor).join(product);
        // Most trees have no snapshot at these inputs, and no lock is taken for them.
        if verified_at(&programs, hash)?.is_none() {
            return Ok(false);
        }
        let donor_cleanup = crate::trees::command_lock(donor)?;
        let local_cleanup = crate::trees::command_lock(&plan.path)?;
        donor_cleanup.try_lock_shared()?;
        local_cleanup.try_lock_shared()?;
        let request = &plan.request;
        let snapshot = {
            let _ordered = ordered(donor)?;
            let Some(name) = verified_at(&programs, hash)? else {
                return Ok(false);
            };
            pin(donor, programs.join(name))?
        };
        let Some(snapshot) = snapshot else {
            return Ok(false);
        };
        let _ordered = ordered(&plan.path)?;
        let all = directory(&plan.path).join(&request.product);
        fs::create_dir_all(&all)?;
        let mut state = super::lock(&self.state);
        if state.held.get(request) == Some(&plan.hash) {
            return Ok(true);
        }
        let mut flights = state.flights.keys();
        if flights.any(|key| key.0 == *request && Some(key) != own) {
            return Ok(false);
        }
        // Both snapshots are immutable. Hard links keep this operation short while the build
        // state is locked. A different volume or a missing program leaves the build to Cargo.
        state.held.remove(request);
        self.store_change(request, &plan.hash, &super::store::Change::NotHeld);
        publish_from(
            &all,
            &snapshot.path,
            &plan.hash,
            &plan.product.programs,
            true,
            |from, to| fs::hard_link(from, to),
        )?;
        installed::install(&snapshot.path, &plan.path, &plan.product.programs)?;
        state.failed.remove(request);
        state.hold(request.clone(), plan.hash.clone());
        self.store_change(request, &plan.hash, &super::store::Change::Held);
        drop(state);
        let _ = sweep(&all);
        Ok(true)
    }

    /// Records that the tree holds the snapshot that `find` names in `all`.
    fn restore_from(
        &self,
        plan: &Plan,
        all: &Path,
        find: fn(&Path, &InputHash) -> io::Result<Option<String>>,
    ) -> io::Result<bool> {
        // A cleanup holds this lock alone while it deletes the tree's snapshots.
        let cleanup = crate::trees::command_lock(&plan.path)?;
        if cleanup.try_lock_shared().is_err() {
            return Ok(false);
        }
        let _ordered = ordered(&plan.path)?;
        // The state stays locked, so that no build of the product starts, and sets the newest
        // snapshot aside, before the tree is recorded as holding this one.
        let mut state = super::lock(&self.state);
        let request = &plan.request;
        if state.held.get(request) == Some(&plan.hash) {
            return Ok(true);
        }
        if state.flights.keys().any(|(other, _)| other == request) {
            return Ok(false);
        }
        let Some(name) = find(all, &plan.hash)? else {
            return Ok(false);
        };
        // A daemon that stops between these steps must not find the replaced snapshot's hash
        // recorded for this one.
        state.held.remove(request);
        self.store_change(request, &plan.hash, &super::store::Change::NotHeld);
        if named(all, LATEST)?.as_ref() != Some(&name) {
            // Taken off the list first, so that it does not count against the others kept.
            let mut names = earlier(all)?;
            names.retain(|other| *other != name);
            keep_earlier(all, &names)?;
            set_aside(all)?;
            fs::write(all.join(LATEST), &name)?;
        }
        installed::install(&all.join(&name), &plan.path, &plan.product.programs)?;
        state.failed.remove(request);
        state.hold(request.clone(), plan.hash.clone());
        self.store_change(request, &plan.hash, &super::store::Change::Held);
        Ok(true)
    }

    /// Plan each program before Cargo starts so an edit during compilation cannot give an
    /// older executable the hash of newer sources. Never widen the test package selection.
    pub(super) fn test_programs(&self, tests: &Plan) -> Vec<TestProgram> {
        if tests.product.test_programs.is_empty()
            || !super::coverage::test_build(&tests.product.build)
            || !tests
                .product
                .build
                .split_whitespace()
                .any(|w| w == super::PACKAGES)
        {
            return Vec::new();
        }
        tests
            .product
            .test_programs
            .iter()
            .filter_map(|(name, package)| {
                let selected = &tests.request.packages;
                let included = if selected.is_empty() {
                    !tests.exclude.contains(package)
                } else {
                    selected.contains(package)
                };
                if !included {
                    return None;
                }
                let plan = self.plan(&tests.request.tree, name, &[]).ok()?;
                let [program] = plan.product.programs.as_slice() else {
                    return None;
                };
                if !test_binary(&plan.product.build, program, package)
                    || plan.product.dir != tests.product.dir
                    || plan.product.outputs != tests.product.outputs
                    || plan.cargo_state != tests.cargo_state
                    || self.is_current(&plan)
                    || self.restores_programs(&plan)
                {
                    return None;
                }
                let path = plan
                    .path
                    .join(format!("{program}{}", std::env::consts::EXE_SUFFIX));
                let before = stamp(&path).ok()?;
                Some(TestProgram { plan, path, before })
            })
            .collect()
    }

    /// Publish before waking any queued build. A missing program or failed copy leaves the
    /// ordinary build responsible for the product, without failing the tests. A test build
    /// that failed may still have replaced a program, which the tree then no longer holds.
    pub(super) fn publish_test_programs(&self, programs: Vec<TestProgram>, built: bool) {
        for TestProgram { plan, path, before } in programs {
            if stamp(&path).ok().flatten() == before {
                continue;
            }
            self.forget_held(&plan.request, &plan.hash);
            if built {
                self.publish_program(&plan);
            }
        }
    }

    /// Another Cargo command also built this program. Only a successful copy can
    /// answer its callers, since they may still be running the previous snapshot.
    pub(super) fn publish_program(&self, plan: &Plan) {
        let request = &plan.request;
        // An edit while Cargo waited for cores or linked the program makes its
        // contents uncertain. Do not answer a waiter with that executable.
        if !self.unchanged(request, &plan.hash) {
            return;
        }
        if publish(
            &plan.path,
            &request.product,
            &plan.hash,
            &plan.product.programs,
            true,
        )
        .is_err()
        {
            return;
        }
        let mut state = super::lock(&self.state);
        state.failed.remove(request);
        state.hold(request.clone(), plan.hash.clone());
        self.store_change(request, &plan.hash, &super::store::Change::Held);
    }
}

/// A standalone program whose final Cargo argument selects its only binary.
/// Keep the package selection explicit so adding a target cannot select a
/// different set of packages or change dependency features.
pub(super) fn binary(plan: &Plan) -> Option<&str> {
    let [program] = plan.product.programs.as_slice() else {
        return None;
    };
    let [cargo, build, flags @ .., bin, name] = plan.args.as_slice() else {
        return None;
    };
    if cargo != "cargo"
        || build != "build"
        || bin != "--bin"
        || Path::new(program).file_name()?.to_str()? != name
    {
        return None;
    }
    let mut args = flags.iter();
    let mut package = false;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--quiet" | "--locked" | "--lib" => {}
            "--profile" => {
                args.next()?;
            }
            "-p" | "--package" => {
                args.next()?;
                package = true;
            }
            _ => return None,
        }
    }
    package.then_some(name)
}

/// The products must differ only in the binary target, the path they publish,
/// and their own input patterns. Each member is still hashed, checked for edits
/// during the build, and published under its own inputs.
pub(super) fn siblings(a: &Plan, b: &Plan) -> bool {
    let (Some(first), Some(second)) = (binary(a), binary(b)) else {
        return false;
    };
    if first == second || a.args[..a.args.len() - 1] != b.args[..b.args.len() - 1] {
        return false;
    }
    let mut other = b.product.clone();
    other.build.clone_from(&a.product.build);
    other.programs.clone_from(&a.product.programs);
    other.inputs.clone_from(&a.product.inputs);
    other == a.product
}
