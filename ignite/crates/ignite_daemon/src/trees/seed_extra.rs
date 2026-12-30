//! On-demand extra cloud build packs configured under `[pool.cloud.packs.<kind>]`.
//!
//! A checkout starts with the default `cloud-target` pack. Extra packs hold separate target
//! directories (such as a nested workspace's build outputs) and are downloaded only when a build
//! or a check family's adapter outputs actually need one of their directories. Each extra pack
//! records its unpacked commit in `.<checkout>.cloud-pack-<kind>` beside the checkout so it stays
//! independent of the default pack's record, `outside` state, and `products` state.
//!
//! A swap throws away what the tree built, and touches every file the branch edits, so their
//! crates and all that depend on them compile again. A landing looks for a pack in each pass, so
//! a pack is taken only when it saves compiling: it is newer than the tree's own last build
//! ([`Trees::note_pack_build`]), and holds a changed crate that the branch's edits do not send
//! back to the compiler anyway ([`saves_compiling`]). On December 30, 2026 a landing that edited
//! the lowest crate of a workspace built it in 27 minutes without a pack. The tip then moved over
//! another crate's manifest, and the second pass compiled everything again, for 29 minutes. A
//! tree that had never unpacked a pack took the first one it found, whatever it had built.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use ignite_core::ids::{Commit, TreeId};
use ignite_core::inputs::{self, CrateGraph, is_within, path_matches};
use ignite_git::{changed, refs, tracked};

use super::super::slots::invalidate_artifacts;
use super::super::{Seeding, Trees};
use super::lookup::{find_kind, newer_kind, recent_kind};
use super::repack::holds;
use super::room::CLEANINGS;
use super::{
    Blocker, Fetch, Found, Outcome, Pack, PackLock, cargo_home, clear, home, lock_for_pack,
    rustc_version, staging, unpack_in_scoped, unusable,
};

/// The commit each tree had checked out at its last successful build into the directories of each
/// kind of extra pack, since it unpacked one.
pub(in crate::trees) type PackBuilds = Mutex<HashMap<(TreeId, String), Commit>>;

/// What a look for an extra build pack decided.
#[derive(Debug)]
enum Choice {
    /// Unpack this pack.
    Take(Found),
    /// Keep the checkout as it is, for the reason given.
    Keep(String),
}

/// The file beside `checkout` that names the commit of the last `kind` pack unpacked into it.
pub(super) fn record_file_for(checkout: &Path, kind: &str) -> PathBuf {
    let name = checkout
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    checkout.with_file_name(format!(".{name}.cloud-pack-{kind}"))
}

/// The directory beside `checkout` where a pack of `kind` is unpacked. It once had the path of
/// [`record_file_for`], so no later pack could be unpacked over the first one.
fn staging_for(checkout: &Path, kind: &str) -> PathBuf {
    staging(checkout).with_extension(format!("cloud-pack-{kind}-new"))
}

/// The commit of the last `kind` pack unpacked into `checkout`, if one was.
pub(super) fn recorded_for(checkout: &Path, kind: &str) -> Option<Commit> {
    let text = fs::read_to_string(record_file_for(checkout, kind)).ok()?;
    Commit::new(text.trim()).ok()
}

/// Directory prefixes whose tracked files may have their mtimes updated when unpacking an extra
/// pack. Derived from `repack_paths` and the parent directories of `dirs`.
fn time_prefixes(dirs: &[String], repack_paths: &[String]) -> Vec<String> {
    let mut prefixes = Vec::new();
    for pattern in repack_paths {
        let prefix = pattern
            .split('*')
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        if !prefix.is_empty() && !prefixes.iter().any(|existing: &String| existing == prefix) {
            prefixes.push(prefix.to_owned());
        }
    }
    for dir in dirs {
        if let Some((parent, _)) = dir.rsplit_once('/')
            && !parent.is_empty()
            && !prefixes.iter().any(|existing| existing == parent)
        {
            prefixes.push(parent.to_owned());
        }
    }
    prefixes
}

/// Whether a pack that holds the crates of the files `newer` as they are checked out saves
/// compiling one. A crate that is, or depends on, one with a file in `again`, which differs from
/// the pack, is compiled with the pack too. A file of no crate, such as a lock file, may change
/// any of them.
fn saves_compiling(newer: &[&String], again: &HashSet<String>, graph: &CrateGraph) -> bool {
    let owner = |path: &String| {
        graph
            .packages
            .iter()
            .filter(|package| is_within(path, &package.dir))
            .max_by_key(|package| package.dir.len())
            .map(|package| package.name.as_str())
    };
    let edited: HashSet<&str> = again.iter().filter_map(owner).collect();
    let owners: HashSet<Option<&str>> = newer.iter().map(|path| owner(path)).collect();
    owners.into_iter().any(|package| {
        package
            .and_then(|package| inputs::closure(package, graph).ok())
            .is_none_or(|closure| !closure.iter().any(|name| edited.contains(name.as_str())))
    })
}

/// The packages of the workspaces that hold `dirs`, or `None` when Cargo cannot say.
fn crates_beside(checkout: &Path, dirs: &[String]) -> Option<CrateGraph> {
    let homes = dirs
        .iter()
        .map(|dir| dir.rsplit_once('/').map_or("", |(home, _)| home));
    let scope = crate::build::CargoScope::directories(homes);
    let tracked = tracked::files(checkout).ok()?;
    crate::build::crate_graph(checkout, &tracked, &scope).ok()
}

/// Decides which `kind` pack to unpack for `checkout`, given its previously recorded commit and
/// the commit of the tree's last build since (if any), and the `repack_paths` that trigger a
/// refresh. `graph` describes the crates that the pack's directories hold.
#[allow(clippy::too_many_arguments)]
fn choose_extra(
    url: &str,
    checkout: &Path,
    kind: &str,
    recorded: Option<&Commit>,
    built: Option<&Commit>,
    repack_paths: &[String],
    graph: &dyn Fn() -> Option<CrateGraph>,
    fetch: &Fetch<'_>,
) -> Result<Choice, String> {
    let head = refs::head(checkout).map_err(|e| e.to_string())?;
    let base = match (recorded, built) {
        (Some(recorded), Some(built)) => Some(holds(checkout, &head, recorded, built)?),
        // It built without a pack, because the mirror had none or the tree was in use.
        (None, Some(built)) => {
            Some(refs::merge_base(checkout, built, &head).map_err(|e| e.to_string())?)
        }
        (recorded, None) => recorded.cloned(),
    };
    let Some(recorded) = &base else {
        let found = match find_kind(url, checkout, kind, &head, None, fetch)? {
            Some(found) => Some(found),
            None => recent_kind(url, checkout, kind, &head, None, fetch).next(),
        };
        return Ok(match found {
            Some(found) => Choice::Take(found),
            None => Choice::Keep(format!(
                "the mirror has no {kind} pack among {head} and its first-parent ancestors"
            )),
        });
    };
    if head == *recorded {
        return Ok(Choice::Keep(format!(
            "the checkout is at {head}, the commit of its {kind} pack or last build"
        )));
    }
    let Some(found) = newer_kind(url, checkout, kind, &head, recorded, fetch)? else {
        return Ok(Choice::Keep(format!(
            "the mirror has no {kind} pack newer than {recorded} among {head} and its nearby or \
             recently indexed first-parent ancestors"
        )));
    };
    if !refs::is_ancestor(checkout, recorded, &found.commit).unwrap_or(false) {
        return Ok(Choice::Keep(format!(
            "the {kind} pack of {} is not newer than the {kind} pack of {recorded}",
            found.commit
        )));
    }
    let differing =
        changed::between(checkout, recorded, &found.commit).map_err(|e| e.to_string())?;
    let counts = |path: &String| {
        repack_paths.is_empty() || repack_paths.iter().any(|p| path_matches(p, path))
    };
    let mut again: HashSet<String> = changed::between(checkout, &found.commit, &head)
        .map_err(|e| e.to_string())?
        .into_iter()
        .collect();
    again.extend(changed::uncommitted(checkout).map_err(|e| e.to_string())?);
    let newer: Vec<&String> = differing
        .iter()
        .filter(|path| counts(path) && !again.contains(*path))
        .collect();
    if newer.is_empty() {
        return Ok(Choice::Keep(format!(
            "the newer {kind} pack of {} has no matching change since {recorded} that is still as \
             that pack has it",
            found.commit
        )));
    }
    if graph().is_some_and(|graph| !saves_compiling(&newer, &again, &graph)) {
        return Ok(Choice::Keep(format!(
            "the newer {kind} pack of {} would save no compiling: every crate changed since \
             {recorded} depends on one that differs from that pack",
            found.commit
        )));
    }
    Ok(Choice::Take(found))
}

impl Trees {
    /// Records that a build into the directories of the extra pack `kind` succeeded in `tree`
    /// at `head`.
    pub(crate) fn note_pack_build(&self, tree: &TreeId, kind: &str, head: Commit) {
        self.pack_builds()
            .insert((tree.clone(), kind.to_owned()), head);
    }

    fn pack_builds(&self) -> std::sync::MutexGuard<'_, HashMap<(TreeId, String), Commit>> {
        self.inner
            .pack_builds
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Ensures `tree` has an unpacked copy of the extra pack `kind` from `url`, downloading it on
    /// first use or refreshing it when a newer pack saves compiling a change that matches
    /// `repack_paths`.
    #[allow(clippy::too_many_arguments)]
    pub fn ensure_extra_cloud_pack(
        &self,
        tree: &TreeId,
        url: &str,
        kind: &str,
        dirs: &[String],
        repack_paths: &[String],
        target: Option<&str>,
        fetch: &Fetch<'_>,
    ) -> Result<Outcome, String> {
        self.ensure_extra_cloud_pack_with(
            tree,
            url,
            kind,
            dirs,
            repack_paths,
            target,
            fetch,
            &super::free_bytes,
        )
    }

    /// [`Trees::ensure_extra_cloud_pack`], measuring free space with `free`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ensure_extra_cloud_pack_with(
        &self,
        tree: &TreeId,
        url: &str,
        kind: &str,
        dirs: &[String],
        repack_paths: &[String],
        target: Option<&str>,
        fetch: &Fetch<'_>,
        free: &dyn Fn(&Path) -> Option<u64>,
    ) -> Result<Outcome, String> {
        let checkout = self
            .path(tree)
            .ok_or_else(|| format!("tree {tree} has no path"))?;
        let url = url.trim_end_matches('/');
        let key = (tree.clone(), kind.to_owned());
        let state = || {
            let built = self.pack_builds().get(&key).cloned();
            (recorded_for(&checkout, kind), built)
        };
        let choose = |(recorded, built): &(Option<Commit>, Option<Commit>)| {
            choose_extra(
                url,
                &checkout,
                kind,
                recorded.as_ref(),
                built.as_ref(),
                repack_paths,
                &|| crates_beside(&checkout, dirs),
                fetch,
            )
        };
        let prior = state();
        let first = match choose(&prior)? {
            Choice::Keep(reason) => return Ok(Outcome::Skipped(reason)),
            Choice::Take(found) => found,
        };
        let rustc = rustc_version(&checkout)?;
        let (cargo_home, home) = (cargo_home()?, home()?);
        let pack = Pack {
            url,
            checkout: &checkout,
            dirs,
            rustc: &rustc,
            cargo_home: &cargo_home,
            home: &home,
            built: None,
            required: repack_paths,
            reserve: 0,
            free,
            fallback: None,
        };
        let mut usable = false;
        let unneeded = |_blocker: &Blocker| {
            if usable {
                return Ok(None);
            }
            let unusable = unusable(&pack, &first, target)?;
            usable = unusable.is_none();
            Ok(unusable)
        };
        let command = match lock_for_pack(self, &checkout, tree, unneeded)? {
            PackLock::Held(lock, _) => lock,
            PackLock::InUse(command) => return Ok(Outcome::InUse(command)),
            PackLock::Unneeded { outcome, .. } => return Ok(outcome),
        };
        // Another command can take a pack, or a build can succeed, while this waits.
        let current = state();
        let choice = if current == prior {
            Choice::Take(first)
        } else {
            choose(&current)?
        };
        match choice {
            Choice::Keep(reason) => Ok(Outcome::Skipped(reason)),
            Choice::Take(found) => {
                self.unpack_extra_locked(tree, &pack, kind, &found, repack_paths, target, command)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn unpack_extra_locked(
        &self,
        tree: &TreeId,
        pack: &Pack<'_>,
        kind: &str,
        found: &Found,
        repack_paths: &[String],
        target: Option<&str>,
        command: fs::File,
    ) -> Result<Outcome, String> {
        let checkout = pack.checkout;
        let _seeding = Seeding::start(checkout.to_path_buf(), tree.clone());
        let _step = crate::steps::during(format!("unpacking the {kind} build pack"));
        let staging = staging_for(checkout, kind);
        let prefixes = time_prefixes(pack.dirs, repack_paths);
        let mut command = Some(command);
        let mut run = || -> Result<Outcome, String> {
            clear(&staging)?;
            let mut command_slot = command.take();
            let result = unpack_in_scoped(pack, found, target, &staging, Some(&prefixes), || {
                if let Some(mut cmd) = command_slot.take() {
                    invalidate_artifacts(&mut cmd).map_err(|error| error.to_string())?;
                }
                self.inner.builds.forget(tree);
                Ok(())
            });
            command = command_slot;
            result
        };
        let mut outcome = run()?;
        for _ in 0..CLEANINGS {
            let Outcome::NoRoom(short) = &outcome else {
                break;
            };
            if self.trim_for_pack(tree, short.missing)? == 0 {
                break;
            }
            outcome = run()?;
        }
        let _ = fs::remove_dir_all(&staging);
        if let Outcome::Unpacked { commit, .. } = &outcome {
            let file = record_file_for(checkout, kind);
            fs::write(&file, format!("{commit}\n"))
                .map_err(|e| format!("{}: {e}", file.display()))?;
            self.pack_builds().remove(&(tree.clone(), kind.to_owned()));
        }
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::super::repack::tests::git;
    use super::*;

    const URL: &str = "https://mirror.example";
    const KIND: &str = "cloud-ignite";
    const PATHS: [&str; 2] = ["ignite/crates/**", "ignite/Cargo.toml"];

    fn history(name: &str, files: &[&str]) -> (PathBuf, Vec<Commit>) {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("ignite-extra-pack-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "--quiet", "-b", "main"]);
        git(&dir, &["config", "user.name", "Test"]);
        git(&dir, &["config", "user.email", "test@example.com"]);
        let mut commits = Vec::new();
        for (n, file) in files.iter().enumerate() {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, format!("{n}")).unwrap();
            git(&dir, &["add", "-A"]);
            git(&dir, &["commit", "--quiet", "-m", &format!("commit {n}")]);
            commits.push(Commit::new(git(&dir, &["rev-parse", "HEAD"])).unwrap());
        }
        (dir, commits)
    }

    fn decide(
        dir: &Path,
        recorded: Option<&Commit>,
        packed: &[&Commit],
    ) -> (Option<Commit>, Vec<String>) {
        decide_after(dir, recorded, None, packed, None)
    }

    /// [`decide`] in a tree that last built at `built` and whose crates are `graph`.
    fn decide_after(
        dir: &Path,
        recorded: Option<&Commit>,
        built: Option<&Commit>,
        packed: &[&Commit],
        graph: Option<&CrateGraph>,
    ) -> (Option<Commit>, Vec<String>) {
        let read = RefCell::new(Vec::new());
        let fetch = |url: &str| {
            read.borrow_mut().push(url.to_owned());
            packed.iter().find_map(|commit| {
                let name = format!("{KIND}-{commit}.tar.zst");
                (url == format!("{URL}/{name}.parts")).then(|| format!("{name}.part-00 10\n"))
            })
        };
        let paths: Vec<String> = PATHS.map(str::to_owned).to_vec();
        let graph = || graph.cloned();
        let choice = choose_extra(URL, dir, KIND, recorded, built, &paths, &graph, &fetch).unwrap();
        let taken = match choice {
            Choice::Take(found) => Some(found.commit),
            Choice::Keep(_) => None,
        };
        (taken, read.into_inner())
    }

    #[test]
    fn initial_unpack_selects_nearest_kind_pack() {
        let (dir, c) = history(
            "initial",
            &[
                "ignite/crates/core/lib.rs",
                "docs/notes.md",
                "engine/src/lib.rs",
            ],
        );
        let (taken, read) = decide(&dir, None, &[&c[0], &c[1]]);
        assert_eq!(taken, Some(c[1].clone()));
        assert!(read.iter().any(|u| u.contains(&format!("{KIND}-"))));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_commit_is_skipped_without_network_reads() {
        let (dir, c) = history("same", &["ignite/crates/core/lib.rs"]);
        let (taken, read) = decide(&dir, Some(&c[0]), &[&c[0]]);
        assert_eq!((taken, read), (None, Vec::new()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn newer_pack_with_matching_repack_path_refreshes() {
        let (dir, c) = history(
            "refresh",
            &[
                "ignite/crates/core/lib.rs",
                "ignite/crates/daemon/lib.rs",
                "docs/notes.md",
                "src/work.rs",
            ],
        );
        let (taken, _) = decide(&dir, Some(&c[0]), &[&c[0], &c[2]]);
        assert_eq!(taken, Some(c[2].clone()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn newer_pack_without_matching_repack_path_is_skipped() {
        let (dir, c) = history(
            "skip-non-match",
            &[
                "ignite/crates/core/lib.rs",
                "engine/src/lib.rs",
                "docs/notes.md",
            ],
        );
        let (taken, _) = decide(&dir, Some(&c[0]), &[&c[0], &c[1]]);
        assert_eq!(taken, None);
        let _ = fs::remove_dir_all(&dir);
    }

    /// `core` and three crates, of which only `alone` does not depend on it.
    fn crates() -> CrateGraph {
        let package = |name: &str, deps: &[&str]| {
            let deps: Vec<String> = deps.iter().map(|d| format!("ignite/crates/{d}")).collect();
            inputs::Package {
                name: name.to_owned(),
                dir: format!("ignite/crates/{name}"),
                target_dirs: Vec::new(),
                dep_dirs: deps.clone(),
                runtime_dep_dirs: deps,
                workspace: "ignite".to_owned(),
                root: "ignite".to_owned(),
            }
        };
        CrateGraph {
            packages: vec![
                package("core", &[]),
                package("daemon", &["core"]),
                package("sim", &["daemon"]),
                package("alone", &[]),
            ],
            ..CrateGraph::default()
        }
    }

    #[test]
    fn a_build_newer_than_the_pack_is_kept() {
        let files = [
            "ignite/crates/core/lib.rs",
            "ignite/crates/daemon/lib.rs",
            "docs/notes.md",
        ];
        let (dir, c) = history("built", &files);
        let take = |built| decide_after(&dir, Some(&c[0]), built, &[&c[1]], None).0;
        assert_eq!(take(None), Some(c[1].clone()));
        assert_eq!(take(Some(&c[0])), Some(c[1].clone()));
        assert_eq!(take(Some(&c[1])), None);
        assert_eq!(take(Some(&c[2])), None);
        // Nor does a tree that built without any pack take one for what it built.
        assert_eq!(
            decide_after(&dir, None, Some(&c[2]), &[&c[1]], None).0,
            None
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// The last commit is the branch's edit, whose crate and dependents compile with any pack.
    #[test]
    fn a_pack_is_taken_only_for_a_crate_that_the_branch_does_not_compile_again() {
        for (name, landed, edited, saves) in [
            ("dependent", "sim/Cargo.toml", "core/lib.rs", false),
            ("dependency", "core/lib.rs", "sim/Cargo.toml", true),
            ("unrelated", "alone/lib.rs", "core/lib.rs", true),
        ] {
            let files = ["core/start.rs", landed, edited].map(|f| format!("ignite/crates/{f}"));
            let (dir, c) = history(name, &files.each_ref().map(String::as_str));
            let graph = crates();
            let taken = decide_after(&dir, Some(&c[0]), Some(&c[0]), &[&c[1]], Some(&graph)).0;
            assert_eq!(taken, saves.then(|| c[1].clone()), "{name}");
            let _ = fs::remove_dir_all(&dir);
        }
        // A manifest of no crate can change all of them.
        let files = [
            "ignite/crates/core/a.rs",
            "ignite/Cargo.toml",
            "ignite/crates/core/b.rs",
        ];
        let (dir, c) = history("workspace", &files);
        let taken = decide_after(&dir, Some(&c[0]), None, &[&c[1]], Some(&crates())).0;
        assert_eq!(taken, Some(c[1].clone()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_file_is_independent_of_default_pack_record() {
        let dir = Path::new("/tmp/checkout-name");
        assert_eq!(
            record_file_for(dir, KIND),
            PathBuf::from("/tmp/.checkout-name.cloud-pack-cloud-ignite")
        );
        assert_ne!(staging_for(dir, KIND), record_file_for(dir, KIND));
    }
}
