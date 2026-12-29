//! On-demand extra cloud build packs configured under `[pool.cloud.packs.<kind>]`.
//!
//! A checkout starts with the default `cloud-target` pack. Extra packs hold separate target
//! directories (such as a nested workspace's build outputs) and are downloaded only when a build
//! or a check family's adapter outputs actually need one of their directories. Each extra pack
//! records its unpacked commit in `.<checkout>.cloud-pack-<kind>` beside the checkout so it stays
//! independent of the default pack's record, `outside` state, and `products` state.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use ignite_core::ids::{Commit, TreeId};
use ignite_core::inputs::path_matches;
use ignite_git::{changed, refs};

use super::super::slots::invalidate_artifacts;
use super::super::{Seeding, Trees};
use super::lookup::{find_kind, newer_kind, recent_kind};
use super::room::CLEANINGS;
use super::{
    Blocker, Fetch, Found, Outcome, Pack, PackLock, cargo_home, clear, home, lock_for_pack,
    rustc_version, staging, unpack_in_scoped, unusable,
};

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

/// Decides which `kind` pack to unpack for `checkout`, given its previously recorded commit (if
/// any) and the `repack_paths` that trigger a refresh.
fn choose_extra(
    url: &str,
    checkout: &Path,
    kind: &str,
    recorded: Option<&Commit>,
    repack_paths: &[String],
    fetch: &Fetch<'_>,
) -> Result<Choice, String> {
    let head = refs::head(checkout).map_err(|e| e.to_string())?;
    let Some(recorded) = recorded else {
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
            "the checkout is already at {head}, the commit of its {kind} pack"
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
    if !differing
        .iter()
        .any(|path| counts(path) && !again.contains(path))
    {
        return Ok(Choice::Keep(format!(
            "the newer {kind} pack of {} has no matching change since {recorded} that is still as \
             that pack has it",
            found.commit
        )));
    }
    Ok(Choice::Take(found))
}

impl Trees {
    /// Ensures `tree` has an unpacked copy of the extra pack `kind` from `url`, downloading it on
    /// first use or refreshing it when a newer pack covers a change matching `repack_paths`.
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
        let prior = recorded_for(&checkout, kind);
        let first = match choose_extra(url, &checkout, kind, prior.as_ref(), repack_paths, fetch)? {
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
        let current = recorded_for(&checkout, kind);
        let choice = if current == prior {
            Choice::Take(first)
        } else {
            choose_extra(url, &checkout, kind, current.as_ref(), repack_paths, fetch)?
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
        let staging = staging(checkout).with_extension(format!("cloud-pack-{kind}"));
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
        let read = RefCell::new(Vec::new());
        let fetch = |url: &str| {
            read.borrow_mut().push(url.to_owned());
            packed.iter().find_map(|commit| {
                let name = format!("{KIND}-{commit}.tar.zst");
                (url == format!("{URL}/{name}.parts")).then(|| format!("{name}.part-00 10\n"))
            })
        };
        let paths: Vec<String> = PATHS.map(str::to_owned).to_vec();
        let choice = choose_extra(URL, dir, KIND, recorded, &paths, &fetch).unwrap();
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

    #[test]
    fn record_file_is_independent_of_default_pack_record() {
        let dir = Path::new("/tmp/checkout-name");
        assert_eq!(
            record_file_for(dir, KIND),
            PathBuf::from("/tmp/.checkout-name.cloud-pack-cloud-ignite")
        );
    }
}
