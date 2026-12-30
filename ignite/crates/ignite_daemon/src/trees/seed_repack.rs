//! Taking a nearer build pack into a cloud tree after its lease.
//!
//! A lease unpacks the mirror's pack nearest the leased commit (`seed_pack.rs`). The worker then
//! writes for 10 to 30 minutes, and `ignite land` rebases the tree onto a tip that has moved on.
//! The gate's build then compiles every commit between the unpacked pack and the new base: when
//! one of them changes a crate that most others depend on, that build took more than 1,400 s on
//! a container's 4 cores, even when the mirror held a pack of a much nearer commit by then.
//!
//! So before a build that compiles, a cloud tree looks for a better pack
//! ([`Trees::refresh_cloud_pack`], called through `crate::cloud_trees::Repack`). A pack is
//! better when the mirror holds it, it is the checked-out commit or one of its first-parent
//! ancestors, it is newer than the pack last unpacked into the tree (which [`recorded`] names),
//! and a file that the configured patterns name changed between the two. It is unpacked as at
//! the lease, which touches every file that differs from the pack's commit, so the worker's own
//! changes are rebuilt.
//!
//! A swap costs a download and throws away what the tree holds, so it must save compiling. When
//! a build has succeeded in the tree since its pack, the tree holds the outputs of that build's
//! `staging` commit, and only a pack newer than that commit is better. A changed file counts
//! only if the newer pack has it as the checkout does: a file that changed again since the pack,
//! or that the worker edited, is compiled either way. And a pack that does not bring the
//! directory the next build compiles into, because it has none or the disk has no room for it,
//! is left after its manifest.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use ignite_core::ids::{Commit, TreeId};
use ignite_core::inputs::path_matches;
use ignite_git::{changed, refs};

use super::super::slots::invalidate_artifacts;
use super::super::{Seeding, Trees};
use super::lookup::newer;
use super::{
    Blocker, Fetch, Found, Outcome, Pack, PackLock, cargo_home, clear, home, lock_for_pack,
    recorded, rustc_version, staging, unpack_in, unusable,
};

/// What a look for a better pack decided.
#[derive(Debug)]
pub(super) enum Choice {
    /// Unpack this pack.
    Take(Found),
    /// Keep the tree's build, for the reason given.
    Keep(String),
}

/// Whether the mirror at `url`, read through `fetch`, holds a better pack for `checkout` than
/// the pack of `recorded`. `paths` are the patterns of which a changed file makes a newer pack
/// better; none makes any change count.
pub(super) fn choose(
    url: &str,
    checkout: &Path,
    recorded: Option<&Commit>,
    built: Option<&Commit>,
    paths: &[String],
    fetch: &Fetch<'_>,
) -> Result<Choice, String> {
    let Some(recorded) = recorded else {
        return Ok(Choice::Keep(
            "no build pack was unpacked into the checkout".to_owned(),
        ));
    };
    let head = refs::head(checkout).map_err(|e| e.to_string())?;
    let base = match built {
        Some(built) => holds(checkout, &head, recorded, built)?,
        None => recorded.clone(),
    };
    let recorded = &base;
    if head == *recorded {
        return Ok(Choice::Keep(format!(
            "the checkout is at {head}, the commit of its pack or last build"
        )));
    }
    let Some(found) = newer(url, checkout, &head, recorded, fetch)? else {
        return Ok(Choice::Keep(format!(
            "the mirror has no pack newer than {recorded} among {head} and its nearby or \
             recently indexed first-parent ancestors"
        )));
    };
    if !refs::is_ancestor(checkout, recorded, &found.commit).unwrap_or(false) {
        return Ok(Choice::Keep(format!(
            "the pack of {} is not newer than the pack of {recorded}",
            found.commit
        )));
    }
    let differing =
        changed::between(checkout, recorded, &found.commit).map_err(|e| e.to_string())?;
    let counts = |path: &String| paths.is_empty() || paths.iter().any(|p| path_matches(p, path));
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
            "the newer pack of {} would save no slow build: no file that makes one slow changed \
             after {recorded} and is still as that pack has it",
            found.commit
        )));
    }
    Ok(Choice::Take(found))
}

/// The commit of the history of `head` whose outputs a tree holds that unpacked the pack of
/// `recorded` and last built at `built`: what that build compiled of the history, when that is
/// newer than the pack.
pub(super) fn holds(
    checkout: &Path,
    head: &Commit,
    recorded: &Commit,
    built: &Commit,
) -> Result<Commit, String> {
    let built = refs::merge_base(checkout, built, head).map_err(|e| e.to_string())?;
    if refs::is_ancestor(checkout, recorded, &built).unwrap_or(false) {
        Ok(built)
    } else {
        Ok(recorded.clone())
    }
}

/// The build a tree is about to run, and what it holds for it.
#[derive(Clone, Copy)]
pub struct NextBuild<'a> {
    /// `[pool.cloud] repack_paths`.
    pub paths: &'a [String],
    /// The commit checked out at the last build that succeeded since the last refresh. It is
    /// read again after a wait, during which such a build can end.
    pub built: &'a dyn Fn() -> Option<Commit>,
    /// The commit at which an earlier build went on without a pack, if one did.
    pub passed: Option<&'a Commit>,
    /// The directory the build compiles into ([`Product::reused_output`]).
    ///
    /// [`Product::reused_output`]: ignite_core::manifest::Product::reused_output
    pub target: Option<&'a str>,
}

impl Trees {
    /// Replaces `tree`'s Cargo target directories with a better pack from the mirror at `url`
    /// ([`choose`]). Waits for the calling verb's own commands that use the existing directories,
    /// and changes nothing while another verb's command uses them ([`Outcome::InUse`]). It does
    /// not wait when the pack's manifest says that it brings nothing or does not fit, nor for a
    /// build that went on without a pack at this commit: once that build succeeds, the tree's
    /// outputs are newer than any pack. It
    /// excludes new readers until the replacement is recorded, and records the pack as
    /// [`Trees::unpack_cloud_pack`] does.
    pub fn refresh_cloud_pack(
        &self,
        tree: &TreeId,
        url: &str,
        next: &NextBuild<'_>,
        fetch: &Fetch<'_>,
    ) -> Result<Outcome, String> {
        self.refresh_cloud_pack_with(tree, url, next, fetch, &super::free_bytes)
    }

    /// [`Trees::refresh_cloud_pack`], measuring free space with `free` ([`Pack::free`]), so a
    /// test does not depend on the free space of the real volume that holds its checkout.
    pub(super) fn refresh_cloud_pack_with(
        &self,
        tree: &TreeId,
        url: &str,
        next: &NextBuild<'_>,
        fetch: &Fetch<'_>,
        free: &dyn Fn(&Path) -> Option<u64>,
    ) -> Result<Outcome, String> {
        let checkout = self
            .path(tree)
            .ok_or_else(|| format!("tree {tree} has no path"))?;
        let url = url.trim_end_matches('/');
        let prior = recorded(&checkout);
        let NextBuild {
            paths,
            built,
            passed,
            target,
        } = *next;
        let built_before = built();
        let choice = choose(
            url,
            &checkout,
            prior.as_ref(),
            built_before.as_ref(),
            paths,
            fetch,
        )?;
        let first = match choice {
            Choice::Keep(reason) => return Ok(Outcome::Skipped(reason)),
            Choice::Take(found) => found,
        };
        let rustc = rustc_version(&checkout)?;
        let (dirs, cargo_home, home) = (self.inner.config.keep.get(), cargo_home()?, home()?);
        let pack = Pack {
            url,
            checkout: &checkout,
            dirs: &dirs,
            rustc: &rustc,
            cargo_home: &cargo_home,
            home: &home,
            built: None,
            required: paths,
            reserve: 0,
            free,
            fallback: None,
        };
        let head = refs::head(&checkout).map_err(|error| error.to_string())?;
        let mut usable = false;
        let unneeded = |blocker: &Blocker| {
            if blocker.building && passed == Some(&head) {
                return Ok(Some(Outcome::InUse(blocker.description.clone())));
            }
            if usable {
                return Ok(None);
            }
            let unusable = unusable(&pack, &first, target)?;
            usable = unusable.is_none();
            Ok(unusable)
        };
        let (command, blocker) = match lock_for_pack(self, &checkout, tree, unneeded)? {
            PackLock::Held(lock, blocker) => (lock, blocker),
            PackLock::InUse(command) => return Ok(Outcome::InUse(command)),
            PackLock::Unneeded {
                blocker,
                waited,
                outcome,
            } => {
                self.record_pack_refresh(tree, &blocker, waited, &outcome);
                return Ok(outcome);
            }
        };
        // Another daemon can take a pack, or a build can succeed, while we wait for the lock.
        let current = recorded(&checkout);
        let built_now = built();
        let choice = if current != prior {
            // Another daemon's pack replaced what this daemon built.
            choose(url, &checkout, current.as_ref(), None, paths, fetch)?
        } else if built_now != built_before {
            choose(
                url,
                &checkout,
                prior.as_ref(),
                built_now.as_ref(),
                paths,
                fetch,
            )?
        } else {
            Choice::Take(first)
        };
        let outcome = match choice {
            Choice::Keep(reason) => Outcome::Skipped(reason),
            Choice::Take(found) => self.replace_with_pack(tree, &pack, &found, target, command)?,
        };
        if let Some(blocker) = &blocker {
            self.record_pack_refresh(tree, blocker, true, &outcome);
        }
        Ok(outcome)
    }

    /// Unpacks `found` over the tree's outputs while `command` excludes every other command.
    fn replace_with_pack(
        &self,
        tree: &TreeId,
        pack: &Pack<'_>,
        found: &Found,
        target: Option<&str>,
        mut command: fs::File,
    ) -> Result<Outcome, String> {
        let checkout = pack.checkout;
        let _seeding = Seeding::start(checkout.to_path_buf(), tree.clone());
        let _step = crate::steps::during("unpacking a nearer cloud build pack");
        let staging = staging(checkout);
        clear(&staging)?;
        let result = unpack_in(pack, found, target, &staging, || {
            invalidate_artifacts(&mut command).map_err(|error| error.to_string())?;
            self.inner.builds.forget(tree);
            Ok(())
        });
        let _ = fs::remove_dir_all(&staging);
        let outcome = result?;
        self.took(tree, checkout, &outcome)?;
        Ok(outcome)
    }
}

#[cfg(test)]
#[path = "seed_repack_tests.rs"]
pub(super) mod tests;
