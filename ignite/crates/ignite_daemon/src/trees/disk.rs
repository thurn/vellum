//! Cleaning one tree's build outputs before its next build.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;
use std::{fs, io};

use ignite_core::ids::TreeId;
use ignite_core::traits::{Error, Result};
use ignite_store::local::{rows, trees as store};

use unchanged::Targets;

use super::{Trees, store_error};

mod largest;
mod objects;
mod removed;
#[cfg(test)]
mod tests;
mod unchanged;

pub(super) const FINGERPRINTS: &str = ".fingerprint";
const UNIT_FOLDERS: [&str; 2] = ["deps", "build"];
const UNIT_FIELDS: [&str; 6] = [
    "features",
    "profile",
    "target",
    "compile_kind",
    "rustflags",
    "path",
];

impl Trees {
    /// Marks a free tree `resetting` for a sweep. Returns its row as it was when it was taken,
    /// or `None` if a lease took it first. The row is read in the same lock as the change of
    /// state, so a lease and release since the caller listed the free trees cannot leave it
    /// writing back a stale `built_commit` or `last_used`.
    pub(super) fn take_for_sweep(&self, id: &str) -> Result<Option<rows::Tree>> {
        let locked = self.lock();
        let Some(row) = store::get(&locked.db, id).map_err(|e| store_error(&e))? else {
            return Ok(None);
        };
        if row.state != store::State::Free.as_str() {
            return Ok(None);
        }
        let taken = store::lease(
            &locked.db,
            id,
            store::State::Resetting,
            None,
            None,
            None,
            &self.now(),
        )
        .map_err(|e| store_error(&e))?;
        Ok(taken.then_some(row))
    }

    /// Writes a swept tree's row back, which frees it. If that write fails, tries once more to
    /// free the tree by changing only its state, so a store error cannot leave it `resetting`
    /// (nothing but a daemon restart would move it). A lease that arrived during the sweep
    /// may be waiting for this tree, even if the sweep found no builds to delete.
    pub(super) fn put_back(&self, row: &rows::Tree) -> Result<()> {
        let locked = self.lock();
        let result = store::upsert(&locked.db, row);
        if result.is_err() {
            let _ = store::transition(
                &locked.db,
                &row.id,
                store::State::Resetting,
                store::State::Free,
                &self.now(),
            );
        }
        drop(locked);
        self.serve_waiters();
        result.map_err(|error| store_error(&error))
    }

    /// Trims replaced builds and incremental caches, then discards configured outputs if the
    /// build still cannot fit. Both passes require the exclusive command lock. `free` is the
    /// caller's reading of the volume, and `needed` the bytes it wants beyond that.
    ///
    /// Trimming measures every build directory, which takes minutes in a full container. The
    /// builds and check commands of one gate each asked for it on the same short disk, so a
    /// single-tree checkout remembers a trim that left nothing more to delete and does not
    /// repeat it at that reading, nor over unchanged targets ([`Self::nothing_to_trim`]). With no outputs to discard either,
    /// the answer is immediate, even while another command uses the tree.
    pub(crate) fn reclaim_for_room(
        &self,
        tree: &TreeId,
        (free, needed): (u64, u64),
        candidates: &BTreeSet<String>,
        may_discard: impl Fn() -> bool,
    ) -> Result<RoomReclaim> {
        let (row, dirs) = {
            let locked = self.lock();
            let row = store::get(&locked.db, tree.as_str())
                .map_err(|error| store_error(&error))?
                .ok_or_else(|| Error::NotFound(format!("build tree {tree}")))?;
            let dirs = self.directories(&locked, &row);
            (row, dirs)
        };
        let path = Path::new(&row.path);
        let is_dir = |dir: &Path| fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir());
        let mut discardable = directories(path, candidates);
        discardable.retain(|dir| is_dir(dir));
        let trim = !self.nothing_to_trim(tree, free, &dirs);
        if !trim && (discardable.is_empty() || !may_discard()) {
            return Ok(RoomReclaim::Cleaned(0));
        }
        let mut guard = match self.probe_cleanup_lock(tree, &row, "")? {
            super::slots::CleanupLock::Acquired(guard) => guard,
            super::slots::CleanupLock::Busy { reason, .. } => {
                return Ok(RoomReclaim::Blocked(reason));
            }
        };
        let _reclaiming = reclaiming(tree, free, needed);
        let mut released = 0;
        let mut fruitless = false;
        if trim {
            released = self.reclaim_locked(tree, &dirs, needed, "the build")?;
            fruitless = released < needed;
        }
        let mut invalidated = false;
        for dir in discardable {
            if !may_discard() {
                break;
            }
            if !is_dir(&dir) {
                continue;
            }
            let bytes = Size::Logical.measure(std::slice::from_ref(&dir))?;
            if !invalidated {
                self.invalidate_outputs(tree, &mut guard)?;
                invalidated = true;
            }
            remove_output(&dir)?;
            released = released.saturating_add(bytes);
            self.freed_beside_trim(tree, bytes);
            self.report_cleanup(format!(
                "discarded {} in {tree} to make room for the build ({bytes} bytes)",
                dir.strip_prefix(path).unwrap_or(&dir).display()
            ));
            self.record_tree_event(
                &self.lock(),
                tree,
                "clean",
                Some("idle compiler outputs".to_owned()),
                Some(bytes),
                None,
            );
        }
        if trim {
            // After the discards, so that they do not count as a change to the targets. The
            // lock is still held, so no command has written to them meanwhile.
            self.record_trim(
                tree,
                fruitless.then(|| free.saturating_add(released)),
                &dirs,
            );
        }
        Ok(RoomReclaim::Cleaned(released))
    }

    /// Whether the last trim of `tree` left nothing to delete, and since then either less than
    /// [`TRIM_AGAIN_BYTES`] has been written, going by the volume's `free` bytes, or nothing has
    /// changed in `dirs`. Free space falls and rises again as commands write and delete files
    /// elsewhere, which leaves a second trim nothing to find.
    fn nothing_to_trim(&self, tree: &TreeId, free: u64, dirs: &[PathBuf]) -> bool {
        let targets = {
            let locked = self.lock();
            let Some(last) = locked.build_space.trimmed_at.get(tree) else {
                return false;
            };
            if free.saturating_add(TRIM_AGAIN_BYTES) > last.free {
                return true;
            }
            last.targets.clone()
        };
        targets.is_some_and(|last| Targets::read(dirs).as_ref() == Some(&*last))
    }

    /// Remembers the free space and the targets after a trim that left nothing to delete, or
    /// forgets the last one for `None`. Only a single-tree checkout remembers: on a machine with
    /// several trees, the others change the free space, which then says nothing about this tree.
    fn record_trim(&self, tree: &TreeId, at: Option<u64>, dirs: &[PathBuf]) {
        let last = at.filter(|_| self.config().checkout_only).map(|free| {
            let targets = Targets::read(dirs).map(Arc::new);
            Trimmed { free, targets }
        });
        let mut locked = self.lock();
        let trimmed = &mut locked.build_space.trimmed_at;
        match last {
            Some(last) => trimmed.insert(tree.clone(), last),
            None => trimmed.remove(tree),
        };
    }

    /// Moves the remembered reading up to `free`. Without this, space that was freed after a
    /// trim would hide the same number of bytes written later.
    pub(crate) fn saw_free(&self, tree: &TreeId, free: u64) {
        if let Some(at) = self.lock().build_space.trimmed_at.get_mut(tree) {
            at.free = free.max(at.free);
        }
    }

    /// Allows for `bytes` deleted by something other than a trim.
    pub(super) fn freed_beside_trim(&self, tree: &TreeId, bytes: u64) {
        if let Some(at) = self.lock().build_space.trimmed_at.get_mut(tree) {
            at.free = at.free.saturating_add(bytes);
        }
    }

    /// Trims replaced builds and incremental caches in `dirs`, the output directories of `tree`,
    /// until `needed` more bytes are free or nothing is left to trim, and returns the bytes freed.
    /// The caller holds the tree's exclusive command lock. `purpose` ends the reported line "to
    /// make room for ...".
    pub(super) fn reclaim_locked(
        &self,
        tree: &TreeId,
        dirs: &[PathBuf],
        needed: u64,
        purpose: &str,
    ) -> Result<u64> {
        let _step = crate::steps::during(format!("reclaiming outputs in {tree} for disk space"));
        let mut passes = Vec::new();
        let eviction = if self.config().checkout_only {
            Eviction::Largest
        } else {
            Eviction::Oldest
        };
        let released = reclaim(
            dirs,
            needed,
            &BTreeSet::new(),
            Size::Logical,
            eviction,
            |stage, bytes| {
                passes.push(stage);
                self.report_cleanup(format!(
                    "cleaned {stage} in {tree} to make room for {purpose} ({bytes} bytes)"
                ));
            },
        )?;
        if released > 0 {
            self.record_tree_event(
                &self.lock(),
                tree,
                "clean",
                Some(passes.join(",")),
                Some(released),
                None,
            );
        }
        Ok(released)
    }

    /// Configured compiler targets that may be discarded for this request. A requested target
    /// and its ancestors must stay in place. A configured child can be a separate Cargo target.
    pub(crate) fn room_candidates(
        &self,
        outputs: &[String],
        requested: &[String],
        other_requests: &[String],
    ) -> BTreeSet<String> {
        let compiled = self.config().compiled_outputs.get();
        let requested: Vec<_> = requested
            .iter()
            .chain(other_requests)
            .map(|dir| dir.to_ascii_lowercase())
            .collect();
        outputs
            .iter()
            .filter(|dir| {
                let candidate = dir.to_ascii_lowercase();
                compiled.contains(*dir)
                    && !requested
                        .iter()
                        .any(|dir| Path::new(dir).starts_with(&candidate))
                    && !other_requests
                        .iter()
                        .any(|dir| Path::new(&candidate).starts_with(dir.to_ascii_lowercase()))
            })
            .cloned()
            .collect()
    }
}

/// The last trim of a tree that left nothing more to delete.
pub(super) struct Trimmed {
    /// The free space after it, raised by any space freed since.
    free: u64,
    targets: Option<Arc<Targets>>,
}

/// A trim that found nothing more to delete is repeated once this much has been written.
const TRIM_AGAIN_BYTES: u64 = ignite_core::capacity::BYTES_PER_GB;

/// Records the time until the guard is dropped as reclaiming, apart from the waits around it.
pub(super) fn reclaiming(tree: &TreeId, free: u64, needed: u64) -> crate::steps::Waiting {
    let gb = crate::build::gb;
    crate::steps::waiting(format!(
        "{} {} GB more in {tree}, with {} GB free",
        crate::steps::waited::DISK_RECLAIM,
        gb(needed),
        gb(free),
    ))
}

pub(crate) enum RoomReclaim {
    Cleaned(u64),
    Blocked(String),
}

pub(crate) fn room_candidate_bytes(path: &Path, candidates: &BTreeSet<String>) -> io::Result<u64> {
    let mut dirs = directories(path, candidates);
    dirs.retain(|dir| fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()));
    Size::Logical.measure(&dirs)
}

pub(super) fn id_of(row: &rows::Tree) -> Result<TreeId> {
    TreeId::new(row.id.clone()).map_err(|e| Error::Invalid(e.to_string()))
}

pub(super) fn remove_output(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Deletes the replaced builds in a Cargo target directory and returns the fingerprint
/// folders of the units deleted. A directory that is not a target directory loses nothing.
///
/// A target directory has profile directories (`<target>/<profile>`, or
/// `<target>/<triple>/<profile>` for a cross build), each with a fingerprint folder per unit.
/// A unit that no other unit depends on is a top-level build, such as a test binary or a
/// program. Top-level units of the same crate, kind and settings are one build made against
/// other dependencies, and of those only the one written last is kept. Every unit that a kept
/// top-level unit depends on, directly or through others, is kept too, and the rest are deleted.
///
/// Comparing only units of the same crate and settings, at every level, deleted builds that
/// were still in use. A unit that runs a build script records 0 for its profile, target and
/// features, so a crate's build-script runs for the `dev` and `test` profiles looked like one
/// unit built twice and one of them was deleted; the next build of that profile then rebuilt the
/// crate and everything above it. Two builds of one library with other features in their
/// dependencies, which two commands resolving features differently both use, went the same way.
fn sweep_superseded(target: &Path, used: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let mut deleted = Vec::new();
    for profile in profile_dirs(target) {
        let units = units(&profile);
        let used = traced_units(&profile, used);
        for unit in replaced(&units, &used) {
            if let Ok(folder) = delete_unit(&profile, &unit.name) {
                deleted.push(folder);
            }
        }
    }
    deleted
}

/// A package-only command is evidence about the units whose target it used. All
/// other units remain roots of the dependency graph for this sweep.
fn sweep_unused<E: From<io::Error>>(
    target: &Path,
    trace: &BTreeSet<PathBuf>,
    before_delete: &mut impl FnMut() -> std::result::Result<(), E>,
) -> std::result::Result<bool, E> {
    if trace.is_empty() {
        return Ok(false);
    }
    let mut deleted = false;
    for profile in profile_dirs(target) {
        let used = traced_units(&profile, trace);
        if used.is_empty() {
            continue;
        }
        let units = units(&profile);
        let used_kinds: HashSet<_> = units
            .iter()
            .filter(|unit| used.contains(unit.name.as_str()))
            .filter_map(|unit| unit.target_kind.as_deref())
            .collect();
        let roots = units.iter().enumerate().filter_map(|(i, unit)| {
            let has_variant = unit
                .target_kind
                .as_deref()
                .is_some_and(|kind| used_kinds.contains(kind));
            (!has_variant || used.contains(unit.name.as_str())).then_some(i)
        });
        for unit in Dependencies::read(&units).discard_except(roots) {
            before_delete()?;
            delete_unit(&profile, &unit.name)?;
            deleted = true;
        }
    }
    Ok(deleted)
}

fn traced_units<'a>(profile: &Path, trace: &'a BTreeSet<PathBuf>) -> HashSet<&'a str> {
    if trace.is_empty() {
        return HashSet::new();
    }
    let folder = profile.join(FINGERPRINTS);
    let folder = ignite_os::paths::canonicalize(&folder).unwrap_or(folder);
    trace
        .iter()
        .filter(|unit| unit.parent() == Some(folder.as_path()))
        .filter_map(|unit| unit.file_name()?.to_str())
        .collect()
}

fn units(profile: &Path) -> Vec<Unit> {
    fs::read_dir(profile.join(FINGERPRINTS))
        .into_iter()
        .flatten()
        .filter_map(io::Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| Unit::read(&entry.path(), &entry.file_name().to_string_lossy()))
        .collect()
}

/// Remove the fingerprint before its outputs. If cleanup is interrupted, Cargo will rebuild
/// the unit instead of trying to read an output that still has a fingerprint but is gone.
fn delete_unit(profile: &Path, name: &str) -> io::Result<PathBuf> {
    let folder = profile.join(FINGERPRINTS).join(name);
    remove_output(&folder)?;
    for files_folder in UNIT_FOLDERS {
        let dir = profile.join(files_folder);
        if !fs::symlink_metadata(&dir).is_ok_and(|meta| meta.is_dir()) {
            continue;
        }
        for file in fs::read_dir(dir)? {
            let file = file?;
            if belongs(&file.file_name().to_string_lossy(), name) {
                remove_output(&file.path())?;
            }
        }
    }
    Ok(folder)
}

/// One unit of a profile directory, as its fingerprint folder describes it.
#[derive(Debug)]
struct Unit {
    /// The folder's name, `<crate>-<hash>`.
    name: String,
    /// The crate, fingerprint filenames and Cargo settings, apart from dependencies.
    kind: String,
    /// The source and target stay the same across builds with different features.
    target_kind: Option<String>,
    written: SystemTime,
    /// The fingerprints Cargo recorded for it, as its dependents record them.
    fingerprints: Vec<u64>,
    /// Its dependencies: each one's name as the unit refers to it and its fingerprint.
    deps: Vec<(String, u64)>,
}

impl Unit {
    fn read(folder: &Path, name: &str) -> Unit {
        let mut fingerprints = Vec::new();
        let mut deps = Vec::new();
        let mut cargo = None;
        let mut kinds = Vec::new();
        if let Ok(files) = fs::read_dir(folder) {
            for file in files.filter_map(io::Result::ok) {
                let file_name = file.file_name().to_string_lossy().into_owned();
                if Path::new(&file_name)
                    .extension()
                    .is_some_and(|e| e == "json")
                {
                    cargo = fs::read_to_string(file.path())
                        .ok()
                        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
                    if let Some(record) = &cargo {
                        deps = read_deps(record);
                    }
                } else if !skipped(&file_name) {
                    kinds.push(file_name);
                    // Cargo writes a fingerprint as the hex of its little-endian bytes and
                    // records it in a dependent's `deps` as the number itself.
                    let text = fs::read_to_string(file.path()).unwrap_or_default();
                    if let Ok(value) = u64::from_str_radix(text.trim(), 16) {
                        fingerprints.push(value.swap_bytes());
                    }
                }
            }
        }
        kinds.sort_unstable();
        let crate_name = name.rsplit_once('-').map_or(name, |(c, _)| c);
        let mut kind = format!("{crate_name}\0{}", kinds.join(","));
        let target_kind = cargo.as_ref().and_then(|record| {
            if kinds.is_empty() {
                return None;
            }
            Some(format!(
                "{kind}\0{}\0{}\0{}",
                record.get("path")?,
                record.get("target")?,
                record.get("compile_kind")?,
            ))
        });
        for field in UNIT_FIELDS {
            kind.push('\0');
            if let Some(value) = cargo.as_ref().and_then(|record| record.get(field)) {
                kind.push_str(&value.to_string());
            }
        }
        Unit {
            name: name.to_owned(),
            kind,
            target_kind,
            written: newest_write(folder),
            fingerprints,
            deps,
        }
    }

    /// The crate's name with `_` for `-`, as a dependent names it.
    fn crate_name(&self) -> String {
        self.name
            .rsplit_once('-')
            .map_or(self.name.as_str(), |(c, _)| c)
            .replace('-', "_")
    }
}

/// The `deps` of a fingerprint's JSON: entries of `[package hash, name, public, fingerprint]`.
fn read_deps(record: &serde_json::Value) -> Vec<(String, u64)> {
    record
        .get("deps")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|dep| {
            let dep = dep.as_array()?;
            Some((dep.get(1)?.as_str()?.to_owned(), dep.get(3)?.as_u64()?))
        })
        .collect()
}

/// The units of one profile directory that no kept build uses ([`sweep_superseded`]).
///
/// A dependency whose fingerprint matches no unit (its unit was rebuilt in place since its
/// dependent was built) keeps every unit of that crate, since which one the dependent will use
/// cannot be told. A build script's own build is named `build_script_build` by the unit that
/// runs it, so that name stands for the dependent's own crate.
fn replaced<'a>(units: &'a [Unit], used: &HashSet<&str>) -> Vec<&'a Unit> {
    let graph = Dependencies::read(units);
    let mut newest: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, unit) in units.iter().enumerate() {
        if graph.depended[i] {
            continue;
        }
        let best = newest.entry(unit.kind.as_str()).or_insert(i);
        if (units[*best].written, &units[*best].name) < (unit.written, &unit.name) {
            *best = i;
        }
    }
    let traced = units
        .iter()
        .enumerate()
        .filter_map(|(i, unit)| used.contains(unit.name.as_str()).then_some(i));
    graph.discard_except(newest.into_values().chain(traced))
}

struct Dependencies<'a> {
    units: &'a [Unit],
    by_fingerprint: HashMap<u64, usize>,
    depended: Vec<bool>,
    unmatched: HashSet<String>,
}

impl<'a> Dependencies<'a> {
    fn read(units: &'a [Unit]) -> Self {
        let by_fingerprint = units
            .iter()
            .enumerate()
            .flat_map(|(i, unit)| unit.fingerprints.iter().map(move |&f| (f, i)))
            .collect::<HashMap<_, _>>();
        let mut depended = vec![false; units.len()];
        let mut unmatched: HashSet<String> = HashSet::new();
        for unit in units {
            for (name, fingerprint) in &unit.deps {
                match by_fingerprint.get(fingerprint) {
                    Some(&i) => depended[i] = true,
                    None if name == "build_script_build" => {
                        unmatched.insert(unit.crate_name());
                    }
                    None => {
                        unmatched.insert(name.clone());
                    }
                }
            }
        }
        Self {
            units,
            by_fingerprint,
            depended,
            unmatched,
        }
    }

    fn discard_except(&self, roots: impl Iterator<Item = usize>) -> Vec<&'a Unit> {
        let mut kept = vec![false; self.units.len()];
        let mut stack: Vec<usize> = roots.collect();
        stack.extend(
            (0..self.units.len()).filter(|&i| self.unmatched.contains(&self.units[i].crate_name())),
        );
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut kept[i], true) {
                continue;
            }
            stack.extend(
                self.units[i]
                    .deps
                    .iter()
                    .filter_map(|(_, fingerprint)| self.by_fingerprint.get(fingerprint).copied()),
            );
        }
        let mut gone: Vec<&Unit> = (0..self.units.len())
            .filter(|&i| !kept[i])
            .map(|i| &self.units[i])
            .collect();
        gone.sort_by(|a, b| a.name.cmp(&b.name));
        gone
    }
}

/// Files of a fingerprint folder that are neither its JSON nor a fingerprint.
fn skipped(file_name: &str) -> bool {
    ["dep-", "output-", "invoked."]
        .iter()
        .any(|prefix| file_name.starts_with(prefix))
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
pub(super) fn profile_dirs(target: &Path) -> Vec<PathBuf> {
    // With a separate build directory, a product can name the artifact profile itself.
    // Its fingerprints live in the build directory, but donor copies still need its lock.
    if is_artifact_profile(target) {
        return vec![target.to_owned()];
    }
    let mut found = profiles_under(target);
    for child in children(target) {
        if !is_fingerprint_dir(&child) && child.join("CACHEDIR.TAG").is_file() {
            found.extend(profiles_under(&child));
        }
    }
    found.sort();
    found.dedup();
    found
}

/// The directories one or two levels under `target` that hold a fingerprint folder.
fn profiles_under(target: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for child in children(target) {
        if is_fingerprint_dir(&child) {
            found.push(child);
            continue;
        }
        found.extend(
            children(&child)
                .into_iter()
                .filter(|grandchild| is_fingerprint_dir(grandchild)),
        );
    }
    found
}

/// The directories directly in `dir`, without following a symbolic link to it.
fn children(dir: &Path) -> Vec<PathBuf> {
    if !fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()) {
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

pub(super) fn is_artifact_profile(dir: &Path) -> bool {
    fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir())
        && dir.join(".cargo-artifact-lock").is_file()
}

fn is_fingerprint_dir(profile: &Path) -> bool {
    fs::symlink_metadata(profile.join(FINGERPRINTS)).is_ok_and(|meta| meta.is_dir())
        || (fs::symlink_metadata(profile.join(".cargo-build-lock"))
            .is_ok_and(|meta| meta.is_file())
            && fs::symlink_metadata(profile.join("build")).is_ok_and(|meta| meta.is_dir()))
}

/// Whether a file in a unit folder belongs to `unit` (`<crate>-<hash>`): `libfoo-1a2b.rlib`,
/// `foo-1a2b.d` and `foo-1a2b` all belong to `foo-1a2b`.
fn belongs(file: &str, unit: &str) -> bool {
    let stem = file.split('.').next().unwrap_or(file);
    stem == unit || stem.strip_prefix("lib") == Some(unit)
}

/// The latest modification time among a folder's entries.
fn newest_write(folder: &Path) -> SystemTime {
    let Ok(entries) = fs::read_dir(folder) else {
        return SystemTime::UNIX_EPOCH;
    };
    entries
        .filter_map(io::Result::ok)
        .filter_map(|entry| entry.metadata().and_then(|m| m.modified()).ok())
        .max()
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

mod ceiling;
pub(crate) use ceiling::trim_incremental_to_budget;
pub(super) use ceiling::{
    CleanupMode, Eviction, Measurement, Size, clean, directories, reclaim, reclaim_unused_caches,
    size,
};
pub(crate) use largest::largest_directories;
