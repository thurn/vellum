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
//!
//! When the rebase did change the change, usually because the worker resolved a conflict, the
//! gate runs again, but only for what the new version can answer differently
//! ([`Landing::reworked`]). It starts from the noted verdict and carries over every family that
//! passed and reads no file whose patch differs between the two versions
//! ([`crate::checks::Carried::repatched`]). A conflict in a document no longer compiles the
//! engine and plays its checks again.
//!
//! Two more kinds of gate leave a note, which then holds the gate's own findings, because the
//! hub gets no verdict for them:
//!
//! - A gate that passed but left checks to the replay, since they fail at its base too. The next
//!   landing of the same change reuses it and runs those checks on its own replay. A verdict at
//!   the hub could not say so to a daemon that predates the list, which would land the change
//!   without running them.
//! - A gate that failed, or that ended early because `staging` moved to a conflict. The families
//!   it finished are carried over as [`Landing::reworked`] says. After a build or listing failure, the
//!   retry can use completed families at the same base. It checks their inputs across both
//!   heads because there may have been no replay to check the combination.
//!
//! On 2026-12-23 landings spent 1,469 minutes building three products, 952 of them for a ticket
//! that had built the same product before. One ticket ran its whole gate twice on one commit,
//! 16 minutes of builds, because the first gate had left a single test to the replay.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::{Verdict, VerdictKey, verdict_settings};
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;

use super::super::base::{MovedTip, without_failed_families};
use super::super::passes::Passed;
use super::super::{Landing, Rebased};
use crate::checks::{Carried, GateRun};
use crate::server::Context;

/// What the last gate of one ticket's landings found on this machine.
#[derive(Serialize, Deserialize)]
struct Noted {
    key: VerdictKey,
    head: Commit,
    at: Timestamp,
    /// The oldest base that a family of the verdict was judged on, when the gate carried it over
    /// from an earlier version of the change; `None` when every family was judged on `key.base`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    since: Option<Commit>,
    /// The findings of a gate that stored no verdict; `None` when the verdict is stored under
    /// `key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kept: Option<Kept>,
}

/// What a gate that stored no verdict found.
#[derive(Serialize, Deserialize)]
struct Kept {
    /// The verdict it would have stored, whose `families` are those the gate finished.
    verdict: Verdict,
    /// The gate passed, apart from the checks in `left`.
    passed: bool,
    /// A build or listing failed. Keep the field name used by earlier daemons.
    #[serde(
        default,
        rename = "build_failed",
        skip_serializing_if = "std::ops::Not::not"
    )]
    build_or_listing_failed: bool,
    /// The checks it left to the replay (see [`Landing::leave_to_replay`]).
    left: Vec<CheckName>,
}

/// A verdict that a landing reuses instead of running its gate.
pub(super) struct Found {
    pub verdict: Verdict,
    /// The base it was earned on, when the branch was rebased since.
    pub on: Option<Commit>,
    /// The checks its gate left to the replay, which this landing must run there.
    pub left: Vec<CheckName>,
}

impl Noted {
    fn build_or_listing_failed(&self) -> bool {
        self.kept
            .as_ref()
            .is_some_and(|kept| kept.build_or_listing_failed)
    }

    fn oldest_base(&self) -> &Commit {
        self.since.as_ref().unwrap_or(&self.key.base)
    }
}

/// How a landing decides which carried families must be re-judged when `staging` moved.
enum ReworkMode {
    ByVerdict,
    ExactTipStrict,
    ExactTipVerdict(Vec<String>),
}

/// An earlier version of a landing's change, some of whose gate passed on another base
/// or an earlier commit on the same base.
pub(in crate::land) struct Reworked {
    pub passed: Passed,
    pub carried: Carried,
    /// The oldest base a family of that gate was judged on.
    pub since: Commit,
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
        since: Option<Commit>,
    ) {
        let noted = Noted {
            key: key.clone(),
            head: head.clone(),
            at: ctx.clock.now(),
            since,
            kept: None,
        };
        self.write_note(ctx, ticket, &noted);
    }

    /// Notes what `gated`, a gate of `ticket` under `key` at `head` that stored no verdict,
    /// found: the whole gate when it `passed` and left only the checks `left` to the replay,
    /// otherwise the families it finished. A gate that finished none keeps the earlier note.
    /// `passed` is not read from `gated`, whose failures a caller may have taken out already.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn note_unstored(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        key: &VerdictKey,
        head: &Commit,
        (gated, passed): (&GateRun, bool),
        left: Vec<CheckName>,
        since: Option<Commit>,
    ) {
        let build_or_listing_failed = gated.build_or_listing_failed();
        let partial = (!passed).then(|| without_failed_families(gated.clone(), &left));
        let gated = partial.as_ref().unwrap_or(gated);
        if gated.scoped.is_empty() {
            return;
        }
        let at = ctx.clock.now();
        let verdict = Verdict {
            key: key.clone(),
            head: head.clone(),
            machine: ctx.machine.as_str().to_owned(),
            passed_at: at,
            families: gated.scoped.clone(),
            left_to_tip: u32::try_from(gated.left).unwrap_or(u32::MAX),
            always_not_run: Vec::new(),
            deferred_builds: gated.deferred_builds.clone(),
            displaced_catches: gated.displaced_catches.clone(),
        };
        let noted = Noted {
            key: key.clone(),
            head: head.clone(),
            at,
            since,
            kept: Some(Kept {
                verdict,
                passed,
                build_or_listing_failed,
                left,
            }),
        };
        self.write_note(ctx, ticket, &noted);
    }

    /// Notes what a gate in exact-tip mode finished so a retry pass can carry over
    /// unaffected families whose inputs did not change.
    pub(in crate::land) fn note_checked_gate(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        (gated, passed): (&GateRun, bool),
        since: Option<Commit>,
    ) {
        let Ok(tree_id) = ctx.git.tree_id(tree) else {
            return;
        };
        let key = VerdictKey {
            tree: tree_id,
            base: at.onto.clone(),
            settings: verdict_settings(&ctx.config),
        };
        self.note_unstored(
            ctx,
            ticket,
            &key,
            &at.head,
            (gated, passed),
            Vec::new(),
            since,
        );
    }

    /// Notes what an ended exact-tip gate finished before `staging` moved or settled.
    pub(in crate::land) fn note_checked_end(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        ended: &std::result::Result<GateRun, MovedTip>,
        since: Option<Commit>,
    ) {
        let gated = match ended {
            Ok(gated) => gated,
            Err(moved) => &*moved.partial,
        };
        self.note_checked_gate(ctx, ticket, tree, at, (gated, false), since);
    }

    fn write_note(&self, ctx: &Context, ticket: &TicketId, noted: &Noted) {
        let dir = self.records.verdicts_dir();
        let now = ctx.clock.now();
        let written = fs::create_dir_all(&dir).and_then(|()| {
            let text = serde_json::to_vec(noted).map_err(std::io::Error::other)?;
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

    /// The verdict that lets `ticket` land without a gate: the one stored under `key`, the
    /// noted one of a gate under `key` that left checks to the replay, or one noted before the
    /// branch was rebased (see [`Landing::rebased_verdict`]).
    pub(super) fn found_verdict(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        key: &VerdictKey,
        at: &Rebased,
        changed: &[String],
    ) -> Option<Found> {
        let stored = self.gate.verdict(ctx, key);
        if let Some(verdict) = stored.filter(|v| crate::verdicts::fresh(ctx, v)) {
            return Some(Found {
                verdict,
                on: None,
                left: Vec::new(),
            });
        }
        let kept = read(&self.note_path(ticket))
            .filter(|noted| noted.key == *key)
            .and_then(|noted| noted.kept)
            .filter(|kept| kept.passed && crate::verdicts::fresh(ctx, &kept.verdict));
        if let Some(kept) = kept {
            return Some(Found {
                verdict: kept.verdict,
                on: None,
                left: kept.left,
            });
        }
        self.rebased_verdict(ctx, ticket, tree, at, changed)
    }

    fn note_path(&self, ticket: &TicketId) -> std::path::PathBuf {
        self.records.verdicts_dir().join(format!("{ticket}.json"))
    }

    /// The verdict noted for `ticket`, with the base it was earned on, when the branch was
    /// rebased since without changing the change: `at` is the branch's base and head now, and
    /// `changed` the files the change touches.
    fn rebased_verdict(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        changed: &[String],
    ) -> Option<Found> {
        let (noted, verdict) = self.noted(ctx, ticket, tree)?;
        if noted.key.base == at.onto || noted.kept.as_ref().is_some_and(|kept| !kept.passed) {
            return None;
        }
        let base = verdict.key.base.clone();
        if !same_change(ctx, (&base, &verdict.head), (&at.onto, &at.head), changed).ok()? {
            return None;
        }
        Some(Found {
            verdict,
            on: Some(base),
            left: noted.kept.map_or_default(|kept| kept.left),
        })
    }

    /// The version of the change that `ticket`'s noted gate judged, with what the gate
    /// of `at.head` carries over from it. A family left to the replay is judged again, since
    /// no replay may have run it.
    pub(super) fn reworked(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        changed: &[String],
    ) -> Option<Reworked> {
        self.reworked_with(ctx, ticket, tree, at, changed, ReworkMode::ByVerdict)
    }

    /// Like [`Landing::reworked`], for an exact-tip landing: in strict mode every family
    /// whose inputs moved on `staging` or in the patch is judged again; in verdict mode
    /// the exact-tip families and build families are judged again when `staging` touches
    /// their inputs.
    pub(in crate::land) fn reworked_exact_tip(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        changed: &[String],
    ) -> Option<Reworked> {
        let mode = match self.exact_tip_families(ctx) {
            Some(families) => ReworkMode::ExactTipVerdict(families),
            None => ReworkMode::ExactTipStrict,
        };
        self.reworked_with(ctx, ticket, tree, at, changed, mode)
    }

    fn reworked_with(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        tree: &Path,
        at: &Rebased,
        changed: &[String],
        mode: ReworkMode,
    ) -> Option<Reworked> {
        let (noted, verdict) = self.noted(ctx, ticket, tree)?;
        let before = (&verdict.key.base, &verdict.head);
        let build_or_listing_failed = noted.build_or_listing_failed();
        let failed = noted.kept.as_ref().is_some_and(|kept| !kept.passed);
        let since = noted.oldest_base().clone();
        let left = noted.kept.map_or_default(|kept| kept.left);
        let mut families = verdict.families;
        families.retain(|family| left.iter().all(|check| check.family() != family));
        let gated = GateRun {
            scoped: families.clone(),
            left: verdict.left_to_tip as usize,
            deferred_builds: verdict.deferred_builds,
            displaced_catches: verdict.displaced_catches,
            ..GateRun::default()
        };
        let strict_exact_tip = matches!(mode, ReworkMode::ExactTipStrict);
        let rejudged = match mode {
            ReworkMode::ExactTipVerdict(only) => Some(only),
            ReworkMode::ByVerdict | ReworkMode::ExactTipStrict => None,
        };
        let same_base = before.0 == &at.onto;
        let (passed, carried) =
            if build_or_listing_failed || strict_exact_tip || (same_base && failed) {
                let mut inputs = ctx.git.changed(before.1, &at.head).ok()?;
                if !same_base {
                    inputs.extend(ctx.git.changed(before.0, &at.onto).ok()?);
                    inputs.extend(ctx.git.repatched(tree, before, (&at.onto, &at.head)).ok()?);
                    inputs.sort();
                    inputs.dedup();
                }
                let passed = Passed::partial(verdict.head, changed.to_vec(), gated);
                let carried = passed.unchanged(inputs);
                (passed, carried)
            } else {
                let repatched = if same_base {
                    ctx.git.changed(before.1, &at.head).ok()?
                } else {
                    ctx.git.repatched(tree, before, (&at.onto, &at.head)).ok()?
                };
                let moved = if same_base {
                    Vec::new()
                } else {
                    ctx.git.changed(before.0, &at.onto).ok()?
                };
                let passed = Passed::new(verdict.head, changed.to_vec(), gated);
                let carried = Carried {
                    families,
                    moved,
                    rejudged,
                    repatched: Some(repatched),
                };
                (passed, carried)
            };
        Some(Reworked {
            passed,
            carried,
            since,
        })
    }

    /// The fresh gate noted for `ticket`, if its oldest base still meets the age limit.
    fn noted(&self, ctx: &Context, ticket: &TicketId, tree: &Path) -> Option<(Noted, Verdict)> {
        let noted = read(&self.note_path(ticket))?;
        if noted.key.settings != verdict_settings(&ctx.config) {
            return None;
        }
        let verdict = match &noted.kept {
            Some(kept) => Some(kept.verdict.clone()),
            None => self.gate.verdict(ctx, &noted.key),
        };
        let verdict = verdict
            .filter(|v| v.key == noted.key && v.head == noted.head)
            .filter(|v| crate::verdicts::fresh(ctx, v))?;
        let committed = ctx.git.committed_at(tree, noted.oldest_base()).ok()?;
        let age_h = ctx.clock.now().seconds_since(committed) / 3600.0;
        (age_h <= ctx.config.land.max_base_age_hours).then_some((noted, verdict))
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
