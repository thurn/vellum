//! Reusing a verdict across a rebase that left the change as it was.
//!
//! A verdict is keyed by the tree and the merge base of the branch with the tip, so a rebase
//! moves the key even when the change's own files are exactly as they were. In the week to
//! 2026-12-16, 130 `ignite land` commands ran a gate again after an earlier gate of the same
//! ticket had passed, with no `ignite test` or `ignite check` in between: 61 core-hours. In the
//! fleet's transcripts, about a third of such retries followed only an `ignite sync` or a `git
//! rebase`. Had the branch stayed on its old base, the landing would have reused the verdict
//! and replayed the change onto the tip, running again only the build families and the overlap
//! checks.
//!
//! So each verdict a landing stores is also noted for its ticket on this machine. When no
//! verdict matches the tree as it is now, the landing looks at that note. It reuses the noted
//! verdict, as earned on its own base, when all of these hold:
//!
//! - the verdict is still fresh, and its base is no older than `max_base_age_hours`;
//! - the change touches the same files before and after the rebase;
//! - the commits between the two bases touch none of those files;
//! - the two heads differ in exactly the files those commits touch.
//!
//! The last three together mean that every file the change touches holds the same text before
//! and after the rebase, and so does its base, so the patch is the same. The landing then
//! treats the verdict's base as the gated base: a replay past it runs the build families and
//! the overlap checks, as it would have without the rebase.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::{Verdict, VerdictKey, verdict_settings};
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;

use super::super::{Landing, Rebased};
use crate::server::Context;

/// The last verdict a landing of one ticket stored on this machine.
#[derive(Serialize, Deserialize)]
struct Noted {
    key: VerdictKey,
    head: Commit,
    at: Timestamp,
}

/// Notes older than this are deleted when another is written: a verdict is fresh for two
/// hours (see [`crate::verdicts::fresh`]).
const KEEP_SECONDS: f64 = 2.0 * 3600.0;

impl Landing {
    /// Notes that the landing of `ticket` stored a verdict under `key` for `head`. A note that
    /// cannot be written costs only a later reuse, so the error is printed and dropped.
    pub(super) fn note_verdict(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        key: &VerdictKey,
        head: &Commit,
    ) {
        let dir = self.records.verdicts_dir();
        let now = ctx.clock.now();
        let noted = Noted {
            key: key.clone(),
            head: head.clone(),
            at: now,
        };
        let written = fs::create_dir_all(&dir).and_then(|()| {
            let text = serde_json::to_vec(&noted).map_err(std::io::Error::other)?;
            fs::write(dir.join(format!("{ticket}.json")), text)
        });
        if let Err(error) = written {
            eprintln!("ignite: the verdict of {ticket} was not noted: {error}");
        }
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let stale =
                read(&entry.path()).is_none_or(|old| now.seconds_since(old.at) > KEEP_SECONDS);
            if stale {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    /// The verdict noted for `ticket`, with the base it was earned on, when the branch was
    /// rebased since without changing the change: `at` is the branch's base and head now, and
    /// `changed` the files the change touches.
    pub(super) fn rebased_verdict(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        changed: &[String],
    ) -> Option<(Verdict, Option<Commit>)> {
        let noted = read(&self.records.verdicts_dir().join(format!("{ticket}.json")))?;
        if noted.key.base == at.onto || noted.key.settings != verdict_settings(&ctx.config) {
            return None;
        }
        let mut verdict = self
            .gate
            .verdict(ctx, &noted.key)
            .filter(|v| v.key == noted.key && v.head == noted.head)
            .filter(|v| crate::verdicts::fresh(ctx, v))?;
        let base = verdict.key.base.clone();
        let committed = ctx.git.committed_at(tree, &base).ok()?;
        if ctx.clock.now().seconds_since(committed) / 3600.0 > ctx.config.land.max_base_age_hours {
            return None;
        }
        if !same_change(ctx, (&base, &verdict.head), (&at.onto, &at.head), changed).ok()? {
            return None;
        }
        // The builds that passed did so on the earlier base only, so none of them is evidence
        // for the commit this landing pushes.
        verdict.verified_builds.clear();
        Some((verdict, Some(base)))
    }
}

fn read(path: &Path) -> Option<Noted> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// Whether the change from `before.0` to `before.1` is the change from `after.0` to `after.1`,
/// which touches `changed`, as the module's header says.
fn same_change(
    ctx: &Context,
    before: (&Commit, &Commit),
    after: (&Commit, &Commit),
    changed: &[String],
) -> Result<bool> {
    let set = |paths: Vec<String>| paths.into_iter().collect::<BTreeSet<_>>();
    let own: BTreeSet<String> = changed.iter().cloned().collect();
    if set(ctx.git.changed(before.0, before.1)?) != own {
        return Ok(false);
    }
    let moved = set(ctx.git.changed(before.0, after.0)?);
    if !moved.is_disjoint(&own) {
        return Ok(false);
    }
    Ok(set(ctx.git.changed(before.1, after.1)?) == moved)
}
