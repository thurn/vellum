//! Keeping a cloud session's `ignite` as new as Ignite's source on the release branch.
//!
//! The container's setup snapshot can be a week old, and so can the `ignite` it built. The
//! setup installs that executable in an executable store, `$HOME/.ignite/bin/<commit>/ignite`,
//! linked from a folder on `PATH`, so [`ExecutableStore::version_of`] names the commit it was
//! built from. When the newest commit that changed Ignite's source (`ignite/`) on the remote's
//! release branch is not in that commit's history, `ignite start` and `ignite land` build the
//! release branch's `ignite` first, store it beside the old one, point the link on `PATH` at it,
//! and run the command again with it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::ids::Commit;
use ignite_core::traits::{Error, Result};
use ignite_git::{refs, run as git};

use crate::cloud_progress::{CheckoutStep, ProgressSink};
use crate::update::{Builder, CheckoutBuilder, ExecutableStore};

#[path = "cloud_binary.rs"]
mod binary;

/// Ignite's own workspace in the repository, as the release builder builds it.
const IGNITE_SOURCE: &str = "ignite/";

/// The worktree every rebuild in a container uses, so that a later one compiles only what changed.
const BUILD_TREE: &str = "cloud-tree";

/// What a cloud session's executable is, against the release branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Version {
    /// It holds every change to Ignite's source on the release branch.
    Current,
    /// Its commit is unknown: it is not in an executable store, as in a test.
    Unknown,
    /// The release branch changed Ignite's source at `newest` since; `master` is the release
    /// branch's tip, which a rebuild builds.
    Behind { newest: Commit, master: Commit },
}

/// How new an executable [`rebuild`] must give.
#[derive(Clone, Copy, Debug)]
pub enum Need<'a> {
    /// The release's own, compiled here when the mirror lacks it. A landing's gate needs it.
    Release,
    /// The release's own or, when the mirror lacks it, the newest build the mirror has of a commit
    /// the release contains. The commit is the running executable's.
    Recent(&'a Commit),
}

/// Fetches the remote's release ref, including custom refs outside `refs/heads/`, and returns
/// the fetched commit. A failed fetch must stop the version check.
pub fn fetch_release(repo: &Path, remote: &str, release: &str) -> Result<Commit> {
    retry_transport(|| refs::remote_tip(repo, remote, release))
}

/// Fetches the whole history when `repo` is a shallow clone. Leasing saved work and comparing
/// the executable against the release both need the commits that a shallow clone omits.
pub fn unshallow(repo: &Path, remote: &str) -> Result<bool> {
    retry_transport(|| {
        if git(repo, ["rev-parse", "--is-shallow-repository"])?.trim() != "true" {
            return Ok(false);
        }
        refs::fetch_history(repo, remote)?;
        Ok(true)
    })
}

fn retry_transport<T>(mut fetch: impl FnMut() -> Result<T>) -> Result<T> {
    match fetch() {
        Err(error) if error.transient_transport() => fetch(),
        result => result,
    }
}

/// Compares the executable's commit with the commit returned by the release fetch. Other
/// commands can update the tracking ref while this comparison runs.
pub fn compare(repo: &Path, master: &Commit, own: Option<&Commit>) -> Result<Version> {
    let Some(own) = own else {
        return Ok(Version::Unknown);
    };
    let newest = git(
        repo,
        [
            "log",
            "-1",
            "--format=%H",
            master.as_str(),
            "--",
            IGNITE_SOURCE,
        ],
    )?;
    if newest.trim().is_empty() {
        return Ok(Version::Current);
    }
    let newest = Commit::new(newest.trim()).map_err(|error| Error::Invalid(error.to_string()))?;
    if newest == *own || refs::is_ancestor(repo, &newest, own)? {
        return Ok(Version::Current);
    }
    Ok(Version::Behind {
        newest,
        master: master.clone(),
    })
}

/// Whether the store that holds `own` (the running executable) already has `master`'s `ignite`,
/// so that [`rebuild`] compiles nothing.
pub fn is_stored(own: &Path, master: &Commit) -> bool {
    store_of(own).is_ok_and(|store| store.has(master))
}

/// Builds `ignite` at `master` in the worktree [`BUILD_TREE`] under `work`, stores it in the
/// executable store that holds `own` (the running executable), and returns the stored
/// executable. The worktree and its compiled output are kept for the session's next rebuild.
///
/// The mirror's builds lag the release by minutes to hours, and the build here takes a container
/// up to 53 minutes, during which its ticket has no checkout. So with [`Need::Recent`] the answer
/// may be an older published build, and `None` when the running executable is as new as any.
pub fn rebuild(
    repo: &Path,
    own: &Path,
    master: &Commit,
    need: Need<'_>,
    work: &Path,
    progress: Option<&Arc<dyn ProgressSink>>,
) -> Result<Option<PathBuf>> {
    rebuild_with(repo, own, master, need, work, progress, |store| {
        binary::install(repo, master, need, work, store)
    })
}

fn rebuild_with(
    repo: &Path,
    own: &Path,
    master: &Commit,
    need: Need<'_>,
    work: &Path,
    progress: Option<&Arc<dyn ProgressSink>>,
    install: impl FnOnce(
        &ExecutableStore,
    ) -> std::result::Result<binary::Published, binary::Unavailable>,
) -> Result<Option<PathBuf>> {
    let store = store_of(own)?;
    if store.has(master) {
        return Ok(Some(store.path(master)));
    }
    let lookup = progress.map(|sink| CheckoutStep::begin(sink, "checkout-binary"));
    std::fs::create_dir_all(work)?;
    // Two commands of the session must not check out and compile in the worktree at once. The
    // lock ends with this function, or with the process.
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(work.join("cloud-tree.lock"))?;
    lock.lock()?;
    if store.has(master) {
        return Ok(Some(store.path(master)));
    }
    if let Some(commit) = binary::stored(repo, master, &store) {
        eprintln!("step     reusing the stored build of ignite at {commit} for {master}");
        return Ok(Some(store.store(master, &store.path(&commit))?));
    }
    match install(&store) {
        Ok(binary::Published::Installed(executable)) => {
            let commit = ExecutableStore::version_of(&executable);
            let commit = commit.as_ref().unwrap_or(master);
            eprintln!("step     using the published build of ignite at {commit}");
            return Ok(Some(executable));
        }
        Ok(binary::Published::KeepOwn) => {
            eprintln!(
                "note     no newer build of ignite is published, so this one runs until the landing"
            );
            return Ok(None);
        }
        Err(unavailable) if matches!(need, Need::Release) => {
            eprintln!("note     {}", unavailable.reason());
        }
        Err(_) => {}
    }
    drop(lookup);
    eprintln!("step     building ignite at {master}");
    let stage = match need {
        Need::Release => "land-release-build",
        Need::Recent(_) => "checkout-build",
    };
    let step = progress.map(|sink| CheckoutStep::begin(sink, stage));
    let built = build_release(repo, master, work, &store);
    if built.is_ok() {
        eprintln!("step     built ignite at {master}");
    } else {
        eprintln!("step     build of ignite at {master} failed");
    }
    if let (Need::Release, Some(sink), Some(step)) = (need, progress, step) {
        step.finish();
        if let Err(error) = sink.progress("land-release-build-finished") {
            eprintln!("note     the release build's completion did not reach the hub: {error}");
        }
    }
    built.map(Some)
}

fn build_release(
    repo: &Path,
    master: &Commit,
    work: &Path,
    store: &ExecutableStore,
) -> Result<PathBuf> {
    let tree = work.join(BUILD_TREE);
    if !tree.join(".git").exists() {
        git(
            repo,
            [
                "worktree",
                "add",
                "--no-checkout",
                "--detach",
                &tree.to_string_lossy(),
                master.as_str(),
            ],
        )?;
    }
    // Only this private build tree needs a sparse checkout. Cone mode includes the
    // root files (including the toolchain) and leaves the ticket's checkout alone.
    git(
        &tree,
        ["sparse-checkout", "set", "--cone", "ignite", ".cargo"],
    )?;
    git(
        &tree,
        [
            "checkout",
            "--quiet",
            "--force",
            "--detach",
            master.as_str(),
        ],
    )?;
    let built = CheckoutBuilder { repo: tree }.build(master)?;
    Ok(store.store(master, &built)?)
}

/// Points every link on `path` (a `PATH` value) named `ignite` that leads to `own` at `new`
/// instead, as the setup linked it.
pub fn relink(path: &std::ffi::OsStr, own: &Path, new: &Path) -> Result<Vec<PathBuf>> {
    let own = ignite_os::paths::canonicalize(own).unwrap_or_else(|_| own.to_path_buf());
    let mut moved = Vec::new();
    for dir in std::env::split_paths(path) {
        let link = dir.join(format!("ignite{}", std::env::consts::EXE_SUFFIX));
        let is_link = std::fs::symlink_metadata(&link).is_ok_and(|meta| meta.is_symlink());
        if !is_link || ignite_os::paths::canonicalize(&link).ok().as_deref() != Some(&own) {
            continue;
        }
        replace_link(&dir, &link, new)
            .map_err(|e| Error::Io(format!("{}: {e}", link.display())))?;
        moved.push(link);
    }
    Ok(moved)
}

/// Points the symbolic link `link` in `dir` at `target`, replacing it in one step.
#[cfg(unix)]
fn replace_link(dir: &Path, link: &Path, target: &Path) -> std::io::Result<()> {
    let partial = dir.join(format!("ignite.partial-{}", std::process::id()));
    let _ = std::fs::remove_file(&partial);
    std::os::unix::fs::symlink(target, &partial)?;
    std::fs::rename(&partial, link)
}

/// A cloud container runs Linux; elsewhere no setup linked `ignite`, so nothing is relinked.
#[cfg(not(unix))]
fn replace_link(_dir: &Path, _link: &Path, _target: &Path) -> std::io::Result<()> {
    Ok(())
}

/// The executable store `own` is in: the folder above its commit's folder.
fn store_of(own: &Path) -> Result<ExecutableStore> {
    let real = ignite_os::paths::canonicalize(own).unwrap_or_else(|_| own.to_path_buf());
    real.parent()
        .and_then(Path::parent)
        .map(ExecutableStore::new)
        .ok_or_else(|| Error::Invalid(format!("{} is in no executable store", own.display())))
}

#[cfg(test)]
#[path = "cloud_version_tests.rs"]
mod tests;
