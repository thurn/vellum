//! What a canonical verifier does while an exclusion that conflicted holds a train.
//!
//! A landing that an earlier train excluded stays on `staging`, so each later train must exclude
//! it again. When later work changed the same lines, that exclusion conflicts, and the hub
//! refuses to have the train verified until the landing's owner resolves it. On December 29,
//! 2026 such a conflict held train 63 from 9:02 AM to 12:39 PM Pacific. Its verifiers swept
//! `master` meanwhile, so the whole verification began 67 minutes past the train's deadline.
//!
//! So a verifier now lists the held head's checks and runs them into the results cache. It
//! claims no lease and reports no evidence, because the head may still change. The round after
//! the hold lists its own head and looks each check up by its input hash, so it finds the
//! verdicts of the checks whose inputs are still the same and runs every other check.
//!
//! - A check that reads a file the deferred landings change is left out, because resolving the
//!   conflict will probably change that file. So is a check with no known inputs, and one whose
//!   cached result the hub does not trust, because the train would run it again.
//! - The checks run in the order in which the train would choose them: the forced ones, then the
//!   others by value. They yield to a train that needs this machine and to a landing's replay
//!   exactly as a sweep of `master` does (see `after`).
//! - Only this platform's own part of the train is run. No other machine runs that part, so its
//!   batches need no claims, which the hub would refuse at a train's head without a lease.
//! - Once nothing is left to run at the head, the sweep of `master` gets the time.

use std::collections::HashSet;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::tipround::shared::train::{
    Action, ExclusionConflict, LandingGroup, Phase, Pin, Record,
};
use ignite_core::traits::{Error, Result};
use serde::{Deserialize, Serialize};

use super::super::coverage::Scope;
use super::super::families::RunPhase;
use super::super::verify::count;
use super::super::{
    FamilyFilter, ListingPhase, Narrowed, TipCheck, TipOutcome, TipRun, TipVerifier, cache, meter,
    split, touches,
};
use super::yields::ListYield;
use super::{Selected, distinct_keys, require_running, send};
use crate::server::Context;

/// The hold during which this verifier ran everything it could at the train's head, saved so
/// that no later round of the same hold lists the head again.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::tip) struct HeldChecks {
    pin: Pin,
    /// The deferred landing whose exclusion conflicted.
    source: Commit,
}

/// The exclusion that conflicted at `record`'s present head and so holds its verification.
pub(super) fn conflict(record: &Record) -> Option<&ExclusionConflict> {
    record
        .exclusion_conflict
        .as_ref()
        .filter(|conflict| conflict.head == record.pin.head)
}

/// What a held head's listing leaves to run.
struct Listed {
    checks: Vec<TipCheck>,
    /// The checks whose own file the train edits.
    edited: HashSet<CheckName>,
    /// How many families could not be listed.
    unlisted: usize,
}

/// Every path that a commit of `groups` changes.
fn changed_by(ctx: &Context, groups: &[LandingGroup]) -> Result<Vec<String>> {
    let mut paths = Vec::new();
    for commit in groups.iter().flat_map(|group| &group.commits) {
        paths.extend(ctx.git.commit_paths(commit)?);
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// Whether another round could still get a verdict for one of `pending` after these `runs`. When
/// checks ran and none got a verdict, the next round would do no better.
fn worth_another_round(pending: &[&TipCheck], runs: &[TipRun]) -> bool {
    let answered = |run: &TipRun| run.outcome != Outcome::Incomplete;
    if !runs.is_empty() && !runs.iter().any(answered) {
        return false;
    }
    // A check that gave up for a reason of its own would only give up again.
    let settled: HashSet<&CheckName> = runs
        .iter()
        .filter(|run| answered(run) || run.reason.is_some())
        .map(|run| &run.check)
        .collect();
    pending.iter().any(|check| !settled.contains(&check.check))
}

impl TipVerifier {
    /// The work for a verifier while `conflict` holds the train at `pin`: the train's other
    /// checks while any is left to run, and then the sweep of `master`.
    pub(super) fn held_or_sweep(
        &self,
        ctx: &Context,
        pin: &Pin,
        conflict: &ExclusionConflict,
        master: &Commit,
    ) -> Option<Selected> {
        let done = self
            .held_checks
            .as_ref()
            .is_some_and(|done| done.pin == *pin && done.source == conflict.source);
        self.portable_candidate(ctx)
            .or_else(|| {
                (!done && !self.work.replay_waits()).then(|| Selected::held_train(pin.clone()))
            })
            .or_else(|| self.sweep_target(ctx, master))
    }

    /// Runs the checks of the held train that `selected` names into the results cache (see the
    /// module documentation).
    pub(in crate::tip) fn run_held(
        &mut self,
        ctx: &Context,
        selected: &Selected,
    ) -> Result<TipOutcome> {
        let pin = selected
            .pin
            .as_ref()
            .ok_or_else(|| Error::Invalid("a held train's round needs its pin".into()))?;
        self.search = None;
        self.require_machine_on()?;
        let mut tally = meter::Tally::default();
        self.metered_deferred(ctx, &pin.head, &mut tally, |this, ctx, tally| {
            this.fill_held(ctx, pin, tally)
        })
    }

    fn fill_held(
        &mut self,
        ctx: &Context,
        pin: &Pin,
        tally: &mut meter::Tally,
    ) -> Result<TipOutcome> {
        let platform = self
            .canonical_platform(ctx)
            .ok_or_else(|| Error::Conflict("this host is not a canonical train verifier".into()))?;
        let head = &pin.head;
        let (_, response) = send(ctx, Action::Show)?;
        let Some(record) = &response.status.active else {
            return Ok(TipOutcome::Superseded { by: head.clone() });
        };
        let Some(conflict) =
            conflict(record).filter(|_| record.pin == *pin && record.phase == Phase::Verifying)
        else {
            let by = record.pin.head.clone();
            return Ok(TipOutcome::Superseded { by });
        };
        let done = HeldChecks {
            pin: pin.clone(),
            source: conflict.source.clone(),
        };
        // An older hub does not name them, and then nothing says which checks to leave out.
        if response.exclusions.is_empty() {
            eprintln!(
                "ignite: the hub did not name the landings that hold train {}, so its checks wait",
                pin.train.0
            );
            self.held_checks = Some(done);
            return Ok(nothing_ran());
        }
        crate::steps::step(format!(
            "running checks of train {} at {head} while the exclusion of {} holds it",
            pin.train.0, conflict.source
        ));
        ctx.git.fetch_commit(head)?;
        let deferred = changed_by(ctx, &response.exclusions)?;
        let base = &record.expected_master;
        let listed = self.list_held(ctx, platform, record, &deferred)?;
        let Listed {
            checks,
            edited,
            unlisted,
        } = match listed {
            Ok(listed) => listed,
            Err(ended) => return Ok(ended),
        };
        let cached = cache::lookup_except(ctx, &checks, &HashSet::new())?;
        let mut pending: Vec<&TipCheck> = checks
            .iter()
            .zip(&cached)
            .filter(|(_, hit)| {
                hit.as_ref()
                    .is_none_or(|hit| hit.outcome == Outcome::Incomplete)
            })
            .map(|(check, _)| check)
            .collect();
        tally.cached = count(checks.len() - pending.len());
        eprintln!(
            "ignite: train {} is held; running {} of its checks without a verdict at {head}, with \
             {} families not listed",
            pin.train.0,
            pending.len(),
            unlisted
        );
        let tickets = response
            .groups
            .iter()
            .flat_map(|group| group.tickets.iter().map(|(ticket, _)| ticket.clone()))
            .collect();
        self.train_order(ctx, (base, head), &edited, &tickets, &mut pending);
        let (ended, runs, elsewhere) = if pending.is_empty() {
            Default::default()
        } else {
            self.run_families(ctx, head, &pending, RunPhase::Held)?
        };
        tally.ran = count(runs.len());
        if let Some(by) = ended {
            tally.budget.get_or_insert_default().unrun =
                split::unrun(pending.iter(), &runs, &elsewhere);
            return Ok(TipOutcome::Superseded { by });
        }
        if !worth_another_round(&pending, &runs) {
            self.held_checks = Some(done);
        }
        Ok(TipOutcome::Swept {
            ran: tally.ran,
            failed: runs
                .into_iter()
                .filter(|run| run.outcome == Outcome::Fail)
                .map(|run| run.check)
                .collect(),
        })
    }

    /// Lists the held head as the train would, and keeps the checks that [`Self::unaffected`]
    /// names. The error is how the round ends when the listing yielded.
    fn list_held(
        &mut self,
        ctx: &Context,
        platform: Os,
        record: &Record,
        deferred: &[String],
    ) -> Result<std::result::Result<Listed, TipOutcome>> {
        let (base, head) = (&record.expected_master, &record.pin.head);
        self.listed.clear();
        self.own_outputs.clear();
        let edited = self.edited_in_train(ctx, base, head)?;
        let filter = FamilyFilter::Edited(Narrowed {
            edited: &edited,
            required: true,
        });
        let mut listing = match self.list_unless_needed(ctx, true, true, || {
            self.candidate_checks_for(ctx, head, ListingPhase::All, filter, false)
        })? {
            Ok(listing) => listing?,
            Err(ListYield::Train(by)) => return Ok(Err(TipOutcome::Superseded { by })),
            Err(ListYield::Replay) => return Ok(Err(nothing_ran())),
        };
        require_running()?;
        listing.train_platform(ctx, platform);
        listing.checks = distinct_keys(std::mem::take(&mut listing.checks));
        self.record_listing(&listing);
        let coverage = ctx.hub.tip_coverage()?;
        let (checks, unlisted) = Scope::new(ctx, self, base, head, &coverage)?.this_round(
            ctx,
            listing.checks,
            listing.unlisted,
            &listing.defer_platforms,
        );
        let edited = self
            .work
            .edited_checks(ctx, base, head, &checks)
            .unwrap_or_default();
        Ok(Ok(Listed {
            checks: self.unaffected(ctx, checks, deferred, &edited),
            edited,
            unlisted: unlisted.len(),
        }))
    }

    /// The checks of `checks` that this machine can run and whose verdict the train can reuse
    /// once the landings that changed `deferred` are out of its way. A check of a family that
    /// runs after `master` moves is one only when the train edits it (see `select`).
    fn unaffected(
        &self,
        ctx: &Context,
        mut checks: Vec<TipCheck>,
        deferred: &[String],
        edited: &HashSet<CheckName>,
    ) -> Vec<TipCheck> {
        let after_master = self.work.after_master_families();
        let now = ctx.clock.now();
        checks.retain(|check| {
            check.runnable
                && check.reuse
                && !check.inputs.is_empty()
                && !touches(deferred, &check.inputs)
                && (!after_master.contains(&check.family) || edited.contains(&check.check))
                && self.held_off.get(&check.key).is_none_or(|at| now >= *at)
        });
        checks
    }

    /// Puts first the checks that the train from `base` to `head` must run, and then the others
    /// by value, as its own selection would (see `select`). Without scores the order stays.
    fn train_order(
        &self,
        ctx: &Context,
        (base, head): (&Commit, &Commit),
        edited: &HashSet<CheckName>,
        tickets: &HashSet<TicketId>,
        checks: &mut Vec<&TipCheck>,
    ) {
        if checks.is_empty() {
            return;
        }
        let Some(scores) = self.score(ctx, base, head, checks) else {
            return;
        };
        let failed = HashSet::new();
        let mut ranked: Vec<(bool, f64, &TipCheck)> = checks
            .iter()
            .map(|&check| {
                let reason = self.forced_reason(ctx, &scores, &failed, edited, tickets, check);
                (reason.is_some(), scores.value(check), check)
            })
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.total_cmp(&a.1)));
        *checks = ranked.into_iter().map(|(_, _, check)| check).collect();
    }
}

fn nothing_ran() -> TipOutcome {
    TipOutcome::Swept {
        ran: 0,
        failed: Vec::new(),
    }
}
