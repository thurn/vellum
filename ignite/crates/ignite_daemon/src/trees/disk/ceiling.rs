//! Measure a tree's output bytes and stop cleaning as soon as it has room to build again.

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use super::super::seed::tree_locks;
use super::{
    children, objects, profile_dirs, remove_output, removed::sweep_removed, sweep_superseded,
    sweep_unused, traced_units,
};

pub(in crate::trees) struct Measurement {
    /// The bytes that deleting the outputs would free ([`Size::Private`]).
    pub private: u64,
    /// The outputs' file sizes ([`Size::Logical`]), counted in the same walk.
    pub logical: u64,
    /// Fingerprint folders used by the last successful Cargo command, including fresh units.
    pub fingerprints: BTreeSet<PathBuf>,
}

impl Measurement {
    pub(in crate::trees) fn read(dirs: &[PathBuf], log: Option<&Path>) -> io::Result<Self> {
        let mut logical = 0_u64;
        let mut private_bytes = private_file_bytes();
        let mut first_link = first_link();
        let private = measure(dirs, |path, meta| {
            if !first_link(meta) {
                return 0;
            }
            logical = logical.saturating_add(meta.len());
            private_bytes(path, meta)
        })?;
        Ok(Self {
            private,
            logical,
            fingerprints: log.map_or_else(BTreeSet::new, fingerprints),
        })
    }

    pub(in crate::trees) fn bytes(&self, size: Size) -> u64 {
        match size {
            Size::Private => self.private,
            Size::Logical => self.logical,
        }
    }
}

/// Outputs are paths within the checkout. Reject symlink ancestors before traversing a path,
/// and count nested outputs only once when measuring.
pub(in crate::trees) fn directories(tree: &Path, outputs: &BTreeSet<String>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for output in outputs {
        let relative = Path::new(output);
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
        {
            continue;
        }
        let path = tree.join(relative);
        if relative.ancestors().skip(1).any(|parent| {
            fs::symlink_metadata(tree.join(parent)).is_ok_and(|meta| meta.is_symlink())
        }) {
            continue;
        }
        dirs.push(path);
    }
    dirs
}

pub(in crate::trees) fn size(dirs: &[PathBuf]) -> io::Result<u64> {
    Size::Private.measure(dirs)
}

#[derive(Clone, Copy)]
pub(in crate::trees) enum Size {
    Private,
    Logical,
}

impl Size {
    pub(in crate::trees) fn measure(self, dirs: &[PathBuf]) -> io::Result<u64> {
        match self {
            Self::Private => measure(dirs, private_file_bytes()),
            Self::Logical => measure(dirs, logical_file_bytes()),
        }
    }
}

fn measure(
    dirs: &[PathBuf],
    mut file_bytes: impl FnMut(&Path, &fs::Metadata) -> u64,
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
            bytes(path, &mut file_bytes).map(|bytes| sum.saturating_add(bytes))
        })
}

fn bytes(path: &Path, file_bytes: &mut impl FnMut(&Path, &fs::Metadata) -> u64) -> io::Result<u64> {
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
        return entries.try_fold(0_u64, |sum, entry| {
            bytes(&entry?.path(), file_bytes).map(|bytes| sum.saturating_add(bytes))
        });
    }
    Ok(if meta.is_file() {
        file_bytes(path, &meta)
    } else {
        0
    })
}

/// File sizes, with files that share an inode counted once. Cargo hard-links top-level outputs
/// to their copies in `deps`, and rustc hard-links the objects a new incremental session reuses
/// from the one before. Deleting one of those names frees nothing, so counting each name would
/// end a cleanup before it had freed the bytes it was asked for.
pub(super) fn logical_file_bytes() -> impl FnMut(&Path, &fs::Metadata) -> u64 {
    let mut first_link = first_link();
    move |_, meta| if first_link(meta) { meta.len() } else { 0 }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn private_file_bytes() -> impl FnMut(&Path, &fs::Metadata) -> u64 {
    logical_file_bytes()
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn private_file_bytes() -> impl FnMut(&Path, &fs::Metadata) -> u64 {
    let mut first_link = first_link();
    move |path, meta| {
        if !first_link(meta) {
            return 0;
        }
        #[cfg(target_os = "macos")]
        let bytes = ignite_os::system::private_file_bytes(path);
        #[cfg(target_os = "linux")]
        let bytes = ignite_os::system::private_file_bytes(path, meta.len());
        bytes.unwrap_or(meta.len())
    }
}

/// Whether this is the first of a file's hard links that one measurement has met.
#[cfg(unix)]
fn first_link() -> impl FnMut(&fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;

    let mut seen = BTreeSet::new();
    move |meta| meta.nlink() == 1 || seen.insert((meta.dev(), meta.ino()))
}

#[cfg(not(unix))]
fn first_link() -> impl FnMut(&fs::Metadata) -> bool {
    |_| true
}

/// Cargo logs the path it opens for every unit's fingerprint, even on a fresh build.
/// Only clean variants of profiles represented in this trace. A Cargo version that emits
/// no identifiable paths, or a build that failed, supplies no evidence to delete variants.
fn fingerprints(log: &Path) -> BTreeSet<PathBuf> {
    let Ok(file) = fs::File::open(log) else {
        return BTreeSet::new();
    };
    let mut used = BTreeSet::new();
    for line in BufReader::new(file)
        .lines()
        .map_while(std::result::Result::ok)
    {
        if line.starts_with("$ ") {
            // Express appends each command to one log.
            used.clear();
        }
        if let Some((_, path)) = line.split_once("::compiler::fingerprint: fingerprint at: ")
            && let Some(unit) = Path::new(path.trim()).parent()
            && unit.is_absolute()
            && crate::cargo_layout::UnitPaths::from_fingerprint(unit).is_some()
        {
            used.insert(unit.to_owned());
        }
    }
    used
}

#[derive(Clone, Copy)]
enum Pass {
    Removed,
    Replaced,
    Variants,
    Profiles,
    Sessions,
    Incremental,
    RemainingProfiles,
    All,
}

/// Which incremental caches go first when some of them must.
#[derive(Clone, Copy)]
pub(in crate::trees) enum Eviction {
    /// The ones used longest ago, for a tree whose builds mostly repeat the last one.
    Oldest,
    /// The largest, for a cloud container. Its checks build several products in turn, and their
    /// caches together do not fit on its disk, so the caches used longest ago are the ones the
    /// next build needs: deleting those made every build of a second check compile from
    /// scratch. The largest caches are the same few at each cleanup, so all the others stay.
    Largest,
}

impl Pass {
    fn label(self) -> &'static str {
        match self {
            Self::Removed => "outputs of crates no workspace contains",
            Self::Replaced => "replaced objects and builds",
            Self::Variants => "stale Cargo fingerprint variants",
            Self::Sessions => "replaced incremental sessions",
            Self::Incremental => "incremental caches",
            Self::Profiles => "least recently built profiles",
            Self::RemainingProfiles => "remaining profiles",
            Self::All => "build directories",
        }
    }

    /// Cleans every directory, whose outputs take `before` bytes, towards `target` bytes
    /// (`(before, target)`).
    fn clean<E: From<io::Error>>(
        self,
        dirs: &[PathBuf],
        used: &BTreeSet<PathBuf>,
        (before, target): (u64, u64),
        size: Size,
        eviction: Eviction,
        before_delete: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<bool, E> {
        let excess = before.saturating_sub(target);
        match self {
            Self::Removed => return Ok(sweep_removed(dirs)?),
            Self::Sessions => return Ok(sweep_sessions(&incremental_caches(dirs)?)?),
            Self::Incremental => {
                let caches = incremental_caches(dirs)?;
                return Ok(trim_incremental(caches, excess, size, eviction)?);
            }
            Self::Profiles => {
                return trim_profiles(dirs, used, excess, target, size, before_delete);
            }
            Self::RemainingProfiles => {
                return remove_profiles(
                    dirs.iter().flat_map(|dir| profile_dirs(dir)).collect(),
                    excess,
                    (dirs, target),
                    size,
                    before_delete,
                );
            }
            _ => (),
        }
        let mut deleted = false;
        for dir in dirs {
            match self {
                Self::Replaced => {
                    deleted |= objects::sweep_objects(dir).files > 0;
                    deleted |= sweep_superseded(dir, used).1;
                }
                Self::Variants => deleted |= sweep_unused(dir, used, before_delete)?,
                Self::Removed
                | Self::Sessions
                | Self::Incremental
                | Self::Profiles
                | Self::RemainingProfiles => unreachable!(),
                Self::All => match fs::symlink_metadata(dir) {
                    Ok(_) => {
                        before_delete()?;
                        remove_output(dir)?;
                        deleted = true;
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => (),
                    Err(error) => return Err(error.into()),
                },
            }
        }
        Ok(deleted)
    }
}

#[derive(Clone, Copy)]
pub(in crate::trees) enum CleanupMode {
    Routine,
    DiskPressure,
    /// Clean down to `ceiling` exactly, used when a single-tree checkout derives its target
    /// size directly from the disk headroom deficit. The passes that make a build compile
    /// again run only while the tree is over `keep` bytes, and stop once it is not.
    ///
    /// A container's shared `target/debug` holds about 14 GB of its 32 GB disk, so restoring the
    /// last few gigabytes of headroom used to delete all of it. The next build wrote the same
    /// bytes back: on December 27, 2026 one landing's `rust-tests` build then took 2,444
    /// CPU-seconds, and the disk was as full as before.
    Headroom {
        keep: u64,
    },
    /// As `Routine`, but a tree of at most `hard` bytes keeps its recorded builds: only the
    /// passes that no build has to compile again for are run (see `Trees::builds_in_use`).
    KeepBuilds {
        hard: u64,
    },
}

/// Cleans toward the ceiling using the initial size measured under the exclusive command lock.
pub(in crate::trees) fn clean<E: From<io::Error>>(
    dirs: &[PathBuf],
    (mut before, ceiling): (u64, u64),
    used: &BTreeSet<PathBuf>,
    size: Size,
    mode: CleanupMode,
    mut before_invalidate: impl FnMut() -> Result<(), E>,
    mut log: impl FnMut(&'static str, u64),
) -> Result<(), E> {
    if before <= ceiling {
        return Ok(());
    }
    // Below the ceiling is enough when the volume has headroom. Under disk pressure,
    // leave room for the next build to write outputs before cleanup is needed again.
    // Headroom mode already includes its buffer in `ceiling`.
    let target = match mode {
        CleanupMode::Routine | CleanupMode::KeepBuilds { .. } => ceiling.saturating_sub(1),
        CleanupMode::DiskPressure => (ceiling - ceiling / 5).saturating_sub(1),
        CleanupMode::Headroom { .. } => ceiling,
    };
    let eviction = match mode {
        CleanupMode::Routine | CleanupMode::KeepBuilds { .. } | CleanupMode::DiskPressure => {
            Eviction::Oldest
        }
        CleanupMode::Headroom { .. } => Eviction::Largest,
    };
    // Keep recorded builds when only replaced outputs or incremental caches are removed.
    let mut invalidated = false;
    let mut before_delete = || -> Result<(), E> {
        if !invalidated {
            before_invalidate()?;
            invalidated = true;
        }
        Ok(())
    };
    // Incremental caches go before any profile. A profile holds recorded builds' outputs, and
    // deleting one (for example `debug` when a newer `clippy` profile is the one kept) made the
    // next build compile the workspace from scratch, while an incremental cache only speeds up
    // a compile. The outputs of removed crates go first of all, because no build reads them.
    for pass in [
        Pass::Removed,
        Pass::Replaced,
        Pass::Sessions,
        Pass::Incremental,
        Pass::Variants,
        Pass::Profiles,
        Pass::RemainingProfiles,
        Pass::All,
    ] {
        let keeps_builds = matches!(
            pass,
            Pass::Removed | Pass::Replaced | Pass::Sessions | Pass::Incremental
        );
        let (enough, target) = match mode {
            CleanupMode::KeepBuilds { hard } if !keeps_builds => (hard.max(target), target),
            CleanupMode::Headroom { keep } if !keeps_builds => (keep.max(target), keep.max(target)),
            _ => (target, target),
        };
        if before <= enough {
            break;
        }
        // Record space recovered even when a pass stops partway through on an error.
        let result = pass.clean(
            dirs,
            used,
            (before, target),
            size,
            eviction,
            &mut before_delete,
        );
        // The caller holds the output locks. A pass that made no changes leaves the
        // previous measurement valid. An error can follow a partial deletion.
        if matches!(result, Ok(false)) {
            continue;
        }
        let after = size.measure(dirs)?;
        log(pass.label(), before.saturating_sub(after));
        result?;
        before = after;
    }
    Ok(())
}

/// Reclaims non-destructive outputs ([`Pass::Removed`], [`Pass::Replaced`], [`Pass::Sessions`]
/// and [`Pass::Incremental`]) from `dirs` until `needed` bytes have been freed or every pass has
/// run. Never invalidates recorded builds. Returns the total bytes freed.
pub(in crate::trees) fn reclaim(
    dirs: &[PathBuf],
    needed: u64,
    used: &BTreeSet<PathBuf>,
    size: Size,
    eviction: Eviction,
    mut log: impl FnMut(&'static str, u64),
) -> io::Result<u64> {
    if needed == 0 {
        return Ok(0);
    }
    let start = size.measure(dirs)?;
    let target = start.saturating_sub(needed);
    let mut before = start;
    let mut noop = || -> io::Result<()> { Ok(()) };
    for pass in [
        Pass::Removed,
        Pass::Replaced,
        Pass::Sessions,
        Pass::Incremental,
    ] {
        if before <= target {
            break;
        }
        let result = pass.clean(dirs, used, (before, target), size, eviction, &mut noop);
        // The caller holds the output locks. A pass that made no changes leaves the
        // previous measurement valid. An error can follow a partial deletion.
        if matches!(result, Ok(false)) {
            continue;
        }
        let after = size.measure(dirs)?;
        log(pass.label(), before.saturating_sub(after));
        result?;
        before = after;
    }
    Ok(start.saturating_sub(before))
}

/// Deletes incremental sessions that a newer one replaced, then whole incremental caches,
/// largest first, until `needed` bytes are gone, while other commands use the tree. Returns the
/// bytes freed.
///
/// Only rustc reads an incremental cache, so a running test or program never misses one. Cargo
/// holds its lock files in a profile directory for as long as it runs rustc there, so this
/// skips a profile whose locks it cannot take, and holds the others until it is done. A build
/// that starts in one of those meanwhile waits for the lock, as it does for another Cargo.
pub(in crate::trees) fn reclaim_unused_caches(
    dirs: &[PathBuf],
    needed: u64,
    mut log: impl FnMut(&'static str, u64),
) -> io::Result<u64> {
    let mut locks = Vec::new();
    let mut idle = Vec::new();
    for profile in dirs.iter().flat_map(|dir| profile_dirs(dir)) {
        // Taking the locks creates their files, so leave a profile without caches alone.
        if profile.join("incremental").is_dir()
            && let Some(held) = tree_locks(std::slice::from_ref(&profile))?
        {
            locks.push(held);
            idle.push(profile);
        }
    }
    let caches = profile_caches(idle)?;
    let start = Size::Logical.measure(&caches)?;
    let mut freed = 0;
    for pass in [Pass::Sessions, Pass::Incremental] {
        if freed >= needed {
            break;
        }
        let changed = if matches!(pass, Pass::Sessions) {
            sweep_sessions(&caches)?
        } else {
            let excess = needed - freed;
            trim_incremental(caches.clone(), excess, Size::Logical, Eviction::Largest)?
        };
        if !changed {
            continue;
        }
        let total = start.saturating_sub(Size::Logical.measure(&caches)?);
        if total > freed {
            log(pass.label(), total - freed);
        }
        freed = total;
    }
    Ok(freed)
}

/// Deletes from each crate's incremental cache every session that a newer finished one replaced.
///
/// When rustc recompiles a crate it writes a new session (`s-<time>-<random>-<hash>`) and leaves
/// the one it started from beside it until the next compile of that crate. It only ever loads
/// the newest finished session, so after an edit about half of the caches' bytes are never read
/// again. Without this pass, a cloud container short of disk deleted whole caches instead, and
/// the next `cargo check` of the client after an edit to `vellum_card` took 253 CPU-seconds
/// in place of 40.
fn sweep_sessions(caches: &[PathBuf]) -> io::Result<bool> {
    let mut deleted = false;
    for cache in caches {
        let mut finished: Vec<(usize, String)> = children(cache)
            .iter()
            .filter_map(|session| session.file_name()?.to_str().map(str::to_owned))
            .filter_map(|name| Some((session_time(&name)?.len(), name)))
            .collect();
        // A longer base-36 time is a later one, and times of one length sort as text.
        finished.sort();
        finished.pop();
        for (_, name) in finished {
            remove_output(&cache.join(&name))?;
            // `s-<time>-<random>.lock` belongs to the session `s-<time>-<random>-<hash>`.
            if let Some((session, _)) = name.rsplit_once('-') {
                remove_output(&cache.join(format!("{session}.lock")))?;
            }
            deleted = true;
        }
    }
    Ok(deleted)
}

/// The time in the name of a finished session, `s-<time>-<random>-<hash>`, in base 36. `None`
/// for a session a compile has not finished, which ends in `-working`, and for any other name.
fn session_time(name: &str) -> Option<&str> {
    let mut parts = name.strip_prefix("s-")?.split('-');
    let (time, _random, hash) = (parts.next()?, parts.next()?, parts.next()?);
    (parts.next().is_none() && hash != "working").then_some(time)
}

/// Every crate's incremental cache (`<profile>/incremental/<crate>-<hash>`) under `dirs`.
fn incremental_caches(dirs: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    profile_caches(dirs.iter().flat_map(|dir| profile_dirs(dir)))
}

fn profile_caches(profiles: impl IntoIterator<Item = PathBuf>) -> io::Result<Vec<PathBuf>> {
    let mut caches = Vec::new();
    for profile in profiles {
        let Ok(entries) = fs::read_dir(profile.join("incremental")) else {
            continue;
        };
        for entry in entries {
            caches.push(entry?.path());
        }
    }
    Ok(caches)
}

/// Deletes whole incremental caches, in the order `eviction` gives, until `excess` bytes are gone.
///
/// Every edit recompiles the crates it touches, and rustc writes a new session directory in
/// each such crate's cache (`<profile>/incremental/<crate>-<hash>/s-<session>`). Deleting all
/// the caches whenever a tree went over its ceiling made the next build of the crate being
/// worked on compile it from scratch, so only as many go as must. A cache never changes what
/// rustc builds, only how fast, so keeping one cannot change a check's result.
fn trim_incremental(
    caches: Vec<PathBuf>,
    excess: u64,
    size: Size,
    eviction: Eviction,
) -> io::Result<bool> {
    let mut before_delete = || Ok(());
    match eviction {
        Eviction::Oldest => remove_oldest(caches, excess, size, &mut before_delete),
        Eviction::Largest => remove_in_order(
            caches,
            excess,
            size,
            |_, bytes| Reverse(bytes),
            None,
            &mut before_delete,
        ),
    }
}

/// Trims a single `incremental` directory to at most `budget` logical bytes by deleting the
/// oldest crate cache directories first.
///
/// Keeps the single newest directory even if it alone exceeds `budget`. Entries that are not
/// real directories (including symlinks) are skipped without being measured or removed.
pub(crate) fn trim_incremental_to_budget(dir: &Path, budget: u64) -> io::Result<u64> {
    match fs::symlink_metadata(dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Ok(0),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let mut caches = Vec::new();
    let mut total = 0_u64;
    for entry in entries {
        let path = entry?.path();
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if !meta.is_dir() {
            continue;
        }
        let bytes = Size::Logical.measure(std::slice::from_ref(&path))?;
        total = total.saturating_add(bytes);
        caches.push((last_written(&path), bytes, path));
    }
    if total <= budget {
        return Ok(0);
    }
    caches.sort();
    // Always preserve the single newest crate cache even when it alone exceeds the budget.
    caches.pop();
    let mut freed = 0_u64;
    for (_, bytes, path) in caches {
        if total <= budget {
            break;
        }
        remove_output(&path)?;
        total = total.saturating_sub(bytes);
        freed = freed.saturating_add(bytes);
    }
    Ok(freed)
}

/// Deletes whole profile directories (`<target>/<profile>` or `<target>/<triple>/<profile>`),
/// the one written longest ago first, until `excess` bytes are gone.
///
/// When the earlier passes left a tree above its cleaning target, the next pass used to delete
/// every build directory, even when the tree was already back under its ceiling. A tree seeded
/// from a donor near the ceiling then lost the copy it had just received, and its next build
/// compiled the whole workspace from nothing. A tree's profiles are mostly independent builds
/// (`debug`, `release`, `clippy`, an iOS simulator target), and a ticket usually builds only one
/// or two of them, so the profiles nobody has built recently go first and the one in use is
/// usually kept. A build directory's `debug` profile that several products share goes after the
/// others, however long ago it was written ([`is_shared_debug_profile`]). Cargo rebuilds a deleted profile from source the next time a command needs it,
/// so this changes how long a build takes, never what it produces.
fn trim_profiles<E: From<io::Error>>(
    dirs: &[PathBuf],
    used: &BTreeSet<PathBuf>,
    excess: u64,
    target: u64,
    size: Size,
    before_delete: &mut impl FnMut() -> Result<(), E>,
) -> Result<bool, E> {
    let mut old = Vec::new();
    for dir in dirs {
        let profiles = profile_dirs(dir);
        let traced: BTreeSet<_> = profiles
            .iter()
            .filter(|profile| !traced_units(profile, used).is_empty())
            .collect();
        let newest = traced
            .is_empty()
            .then(|| {
                profiles
                    .iter()
                    .max_by_key(|path| (is_shared_debug_profile(path), last_written(path)))
            })
            .flatten();
        old.extend(
            profiles
                .iter()
                .filter(|profile| Some(*profile) != newest && !traced.contains(profile))
                .cloned(),
        );
    }
    remove_profiles(old, excess, (dirs, target), size, before_delete)
}

/// Whether `path` is the `debug` profile of a build directory that is separate from the artifact
/// directory: it has Cargo's `.cargo-build-lock` and no `.cargo-lock`. Several products build in
/// it, so deleting it makes each of them compile from nothing. On December 25, 2026, 12 of 13
/// slow cold builds in cloud containers followed a cleanup that had deleted every build directory
/// or an older shared `target/debug`.
fn is_shared_debug_profile(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "debug")
        && path.join(".cargo-build-lock").is_file()
        && !path.join(".cargo-lock").is_file()
}

/// Deletes profile directories, a shared `debug` profile last and otherwise the one written
/// longest ago first, until the outputs under `goal`'s directories take at most its bytes.
fn remove_profiles<E: From<io::Error>>(
    paths: Vec<PathBuf>,
    excess: u64,
    goal: (&[PathBuf], u64),
    size: Size,
    before_delete: &mut impl FnMut() -> Result<(), E>,
) -> Result<bool, E> {
    remove_in_order(
        paths,
        excess,
        size,
        |path, bytes| (is_shared_debug_profile(path), last_written(path), bytes),
        Some(goal),
        before_delete,
    )
}

/// Deletes `paths` in order of their [`last_written`] time, oldest first, until `excess` bytes
/// are gone.
fn remove_oldest<E: From<io::Error>>(
    paths: Vec<PathBuf>,
    excess: u64,
    size: Size,
    before_delete: &mut impl FnMut() -> Result<(), E>,
) -> Result<bool, E> {
    remove_in_order(
        paths,
        excess,
        size,
        |path, bytes| (last_written(path), bytes),
        None,
        before_delete,
    )
}

/// Deletes `paths` in ascending order of `key`, given each path and its bytes, until `excess`
/// bytes are gone. Paths that hold no bytes stay.
///
/// A path's own size can overstate what deleting it frees: Cargo hard-links an artifact profile's
/// files to the build directory's `deps`. With a `verified_goal` of directories and the bytes to
/// bring them down to, the directories are measured again before stopping.
fn remove_in_order<K: Ord, E: From<io::Error>>(
    paths: Vec<PathBuf>,
    excess: u64,
    size: Size,
    key: impl Fn(&Path, u64) -> K,
    verified_goal: Option<(&[PathBuf], u64)>,
    before_delete: &mut impl FnMut() -> Result<(), E>,
) -> Result<bool, E> {
    let mut entries = Vec::new();
    for path in paths {
        let bytes = size.measure(std::slice::from_ref(&path))?;
        if bytes > 0 {
            entries.push((key(&path, bytes), path, bytes));
        }
    }
    entries.sort();
    entries.dedup_by(|a, b| a.1 == b.1);
    let mut remaining = excess;
    let mut freed = 0_u64;
    let mut deleted = false;
    for (_, path, bytes) in entries {
        if freed >= remaining {
            let Some((dirs, goal)) = verified_goal else {
                break;
            };
            let current = size.measure(dirs)?;
            if current <= goal {
                break;
            }
            remaining = current - goal;
            freed = 0;
        }
        before_delete()?;
        remove_output(&path)?;
        freed = freed.saturating_add(bytes);
        deleted = true;
    }
    Ok(deleted)
}

/// The newest modification time of a path and its direct children. Rustc adds a session
/// directory to a crate's cache each time it compiles the crate, which updates both.
fn last_written(path: &Path) -> SystemTime {
    let modified = |path: &Path| {
        fs::symlink_metadata(path)
            .and_then(|meta| meta.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH)
    };
    let children = fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(Result::ok);
    children
        .map(|entry| modified(&entry.path()))
        .fold(modified(path), SystemTime::max)
}
