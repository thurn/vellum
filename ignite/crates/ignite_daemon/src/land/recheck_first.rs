//! A landing after a gate that refused the change for its own failures runs those checks alone
//! first (`[land] recheck_failures_first`).
//!
//! The gate starts every family in scope at once and builds every product they need (see
//! "Failing fast" in `checks/mod.rs`). So a landing whose last gate failed built every product
//! and started every family again, even when the check that had just failed failed again
//! first. In the week of December 10 to 16, 2026, 63 failed gates on jarvis followed an
//! earlier failed gate in the same session, and cost 21.2 core-hours.
//!
//! Now, when a gate refuses a landing with the reply that the failure is the change's own (see
//! [`super::replies::failure_is_yours`]), the daemon's database keeps the failed checks and the
//! commit the gate ran on, keyed by ticket. The ticket's next gate at another commit first runs
//! those checks alone, as `ignite test <checks>` would, building only what they need (see
//! [`LandGate::recheck`]). If one still fails, the landing is refused with the usual failed-gate
//! reply and no other family starts. If they all pass, the full gate runs as before and answers
//! them from the result cache. A check with an open regression ticket other than the landing's
//! own is left out, because its failure is staging's, and so is one the landing found failing
//! at its base. The row is forgotten once the ticket's gate passes, the ticket lands, or its
//! claim ends (release or close).
//! Cloud workers can commit a fix and run the next landing directly, saving a separate test
//! command. A refusal that offers this path requires a new fix before the worker retries.
//!
//! Every gate, the first one too, is preceded by the checks of `[land] recheck_on_overlap`,
//! which need no build (see [`Landing::refuse_before_building`]).
//!
//! The express lane is left out: it runs a fixed list of commands, which cannot be named or
//! run one check at a time.
//!
//! [`LandGate::recheck`]: super::env::LandGate::recheck

use std::path::Path;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Reply;
use ignite_core::protocol::hub::IncompleteReason;
use ignite_store::local::{land_broken_bases, land_refusals};

use super::base::{Pass, describe_unresolved};
use super::build_errors::{Builds, LeftBuilds};
use super::env::{CheckVerdict, GateTree};
use super::evidence;
use super::replies::{failed_gate, failure_is_yours};
use super::{Landing, Rebased};
use crate::checks::{CheckRun, Excused, Failure, GateRun, RunOptions};
use crate::server::Context;
use crate::steps;

/// Whether `failure` is one the change can cause and a recheck can see again: a check that
/// failed, or one that could not run because a product it needs did not build.
fn counts(failure: &Failure) -> bool {
    failure.outcome == Outcome::Fail
        || (failure.outcome == Outcome::Incomplete
            && failure.reason == Some(IncompleteReason::BuildFailed))
}

/// The run that `verdicts` of [`super::env::LandGate::run_checks`] make: each check's outcome,
/// and a failure, with what it said, for each that did not pass.
pub(super) fn run_of(verdicts: &[CheckVerdict]) -> CheckRun {
    let mut run = CheckRun::default();
    for verdict in verdicts {
        run.outcomes.push((verdict.check.clone(), verdict.outcome));
        if matches!(verdict.outcome, Outcome::Pass | Outcome::Flaky) {
            continue;
        }
        run.failures.push(Failure {
            check: verdict.check.clone(),
            outcome: verdict.outcome,
            at: None,
            message: Some(verdict.output.clone()).filter(|output| !output.is_empty()),
            output: None,
            reason: verdict
                .build_failed
                .then_some(IncompleteReason::BuildFailed),
        });
    }
    run
}

impl Landing {
    /// Records the ordinary gate's result and builds a refusal if it failed.
    pub(super) fn gate_refusal(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        rebased: &Rebased,
        gated: &GateRun,
        gate_path: &Path,
    ) -> Option<Reply> {
        let recorded = self.note_gate(ctx, ticket, &rebased.head, gated);
        self.note_broken_base(ticket, &rebased.onto, gated);
        let recheck_on_retry =
            recorded && ctx.config.land.recheck_failures_first && super::publish::is_cloud(ctx);
        (!gated.run.passed()).then(|| {
            failed_gate(
                &ctx.config.repository.staging,
                rebased,
                gated,
                gate_path,
                recheck_on_retry,
            )
        })
    }

    /// Records what `gated`, the gate of `ticket` on `head`, says for its next landing: the
    /// checks it failed when it refused the change for its own failures, or nothing once it
    /// passed. Returns whether this refusal recorded checks that the next landing can recheck.
    fn note_gate(&self, ctx: &Context, ticket: &TicketId, head: &Commit, gated: &GateRun) -> bool {
        if !gated.run.passed() {
            self.forget_lost_passes(ticket);
        }
        let Some(db) = &self.emergency_db else {
            return false;
        };
        let conn = db.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // A refusal without a comparison may be wrong, so the next landing must reach the
        // comparison and not be refused here first.
        let written = if gated.run.passed() || gated.not_compared {
            land_refusals::forget(&conn, ticket.as_str()).map(|()| false)
        } else if failure_is_yours(gated) {
            let mut checks: Vec<&str> = gated
                .run
                .failures
                .iter()
                .filter(|failure| counts(failure))
                .map(|failure| failure.check.as_str())
                .collect();
            checks.sort_unstable();
            checks.dedup();
            if checks.is_empty() {
                return false;
            }
            let at = ctx.clock.now().millis();
            land_refusals::record(
                &conn,
                ticket.as_str(),
                &checks.join("\n"),
                head.as_str(),
                at,
            )
            .map(|()| true)
        } else {
            return false;
        };
        match written {
            Ok(recorded) => recorded,
            Err(error) => {
                eprintln!("ignite: the gate's failures of {ticket} were not recorded: {error}");
                false
            }
        }
    }

    /// Forgets the failures and lost passes recorded for `ticket`, once it has landed.
    pub(super) fn forget_refusal(&self, ticket: &TicketId) {
        self.forget_lost_passes(ticket);
        if let Some(db) = &self.emergency_db {
            let conn = db.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Err(error) = land_refusals::forget(&conn, ticket.as_str()) {
                eprintln!("ignite: the gate's failures of {ticket} were not forgotten: {error}");
            }
            if let Err(error) = land_broken_bases::forget(&conn, ticket.as_str()) {
                eprintln!("ignite: the broken base of {ticket} was not forgotten: {error}");
            }
        }
    }

    /// Runs the checks of `[land] recheck_on_overlap`, which need no build, before the gate of
    /// `pass` builds anything. Returns a refused gate when one fails here and passes, or did not
    /// exist, on the commit the change was rebased onto. `None` otherwise: the gate judges a
    /// failure that `staging` shares.
    ///
    /// Such a check's repair changes the files that everything else is built from, so the rest
    /// of a gate run beside it is wasted. In the 24 hours to 8:35 PM Pacific on 2026-12-30, a
    /// file length check refused 46 landing passes, and where it was the only failure the worker
    /// was told after a median of 9.3 minutes.
    fn refuse_before_building(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        excused: &Excused,
    ) -> Option<GateRun> {
        let checks: Vec<CheckName> = (ctx.config.land.recheck_on_overlap.iter())
            .filter(|check| !excused.contains_key(*check))
            .cloned()
            .collect();
        if checks.is_empty() {
            return None;
        }
        steps::step("running the checks that can refuse the landing before any build");
        let started = ctx.clock.now();
        let verdicts = self
            .gate
            .run_before_building(ctx, pass.tree, &checks, pass.options);
        let failed: Vec<CheckName> = (verdicts.iter())
            .filter(|verdict| verdict.outcome == Outcome::Fail)
            .map(|verdict| verdict.check.clone())
            .collect();
        if failed.is_empty() {
            return None;
        }
        // The comparison can wait for a tree, so no other landing waits for this one's push.
        if let Some(turns) = pass.turns {
            turns.end();
        }
        let compared = match self.compared_at_base(ctx, pass, &failed, &[]) {
            Ok(compared) => compared,
            // The comparison may have left the landing's tree at the base, so no gate may
            // run in it now.
            Err(why) => {
                self.gate.tip_unknown(&failed, pass.options);
                return Some(GateRun {
                    run: run_of(&verdicts),
                    seconds: ctx.clock.now().seconds_since(started).max(0.0),
                    base: Some(format!("not compared with the tip: {why}")),
                    ..GateRun::default()
                });
            }
        };
        let blamed: Vec<CheckName> = (failed.into_iter())
            .filter(|check| !compared.known.contains_key(check))
            .filter(|check| {
                !compared.passed.is_empty()
                    || compared.verdicts.iter().any(|at_base| {
                        at_base.check == *check
                            && (at_base.absent
                                || matches!(at_base.outcome, Outcome::Pass | Outcome::Flaky))
                    })
            })
            .collect();
        if blamed.is_empty() {
            return None;
        }
        let reported: Vec<CheckVerdict> = (verdicts.into_iter())
            .filter(|verdict| verdict.outcome != Outcome::Fail || blamed.contains(&verdict.check))
            .collect();
        let mut refused = GateRun {
            run: run_of(&reported),
            seconds: ctx.clock.now().seconds_since(started).max(0.0),
            ..GateRun::default()
        };
        if compared.passed.is_empty() {
            let older = !pass.onto_tip;
            let staging = &ctx.config.repository.staging;
            describe_unresolved(
                &mut refused,
                &blamed,
                &compared.verdicts,
                pass,
                older,
                staging,
            );
        } else {
            evidence::refuse(&mut refused, &blamed, &compared);
        }
        Some(refused)
    }

    /// The refusal of [`Landing::refuse_before_building`] or of [`Landing::recheck_first`] for
    /// the gate of `pass`. `staging` may not compile either, so a refusal for failed builds alone stands only when the change is at fault for
    /// one of them (see [`Landing::judge_builds`]). Otherwise the full gate runs.
    pub(super) fn recheck_before_gate(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        excused: &Excused,
    ) -> Option<GateRun> {
        if let Some(refused) = self.refuse_before_building(ctx, pass, excused) {
            return Some(refused);
        }
        let head = &pass.rebased.head;
        let mut refused = self.recheck_first(ctx, pass.tree, head, pass.options, excused)?;
        let failed = |failure: &Failure| failure.outcome == Outcome::Fail;
        if refused.run.failures.iter().any(failed) {
            return Some(refused);
        }
        if let Some(turns) = pass.turns {
            turns.end();
        }
        // The gate compares again those that `staging` shares, and leaves them out itself.
        let mut left = excused.clone();
        let judged = self.judge_builds(
            ctx,
            pass,
            &mut refused,
            &mut left,
            &mut LeftBuilds::default(),
        );
        matches!(judged, Builds::Refused).then_some(refused)
    }

    /// Runs the checks the last gate of `options.ticket` refused it for alone in `tree` at
    /// `head`, before the full gate. Returns the run as a refused gate when one of them still
    /// fails; `None` when the full gate should run: none is recorded, the last gate ran on
    /// `head` too, every one is left out, or they all passed.
    pub(super) fn recheck_first(
        &self,
        ctx: &Context,
        tree: &GateTree,
        head: &Commit,
        options: &RunOptions,
        excused: &Excused,
    ) -> Option<GateRun> {
        if !ctx.config.land.recheck_failures_first {
            return None;
        }
        let ticket = options.ticket.as_ref()?;
        let (checks, last_head) = {
            let conn = self.emergency_db.as_ref()?.lock().ok()?;
            land_refusals::get(&conn, ticket.as_str()).ok()??
        };
        if last_head == head.as_str() {
            return None;
        }
        // Use the gate's ticket-scoped lookup, which cloud work tokens can read. If the
        // read fails, leave attribution to the full gate.
        let regressions = ctx.hub.gate_regressions(ticket).ok()?;
        let open_other: Vec<CheckName> = regressions
            .iter()
            .filter(|open| open.ticket != *ticket)
            .map(|open| open.check.clone())
            .collect();
        let checks: Vec<CheckName> = checks
            .lines()
            .filter_map(|name| name.parse().ok())
            .filter(|check| !excused.contains_key(check))
            .filter(|check| !open_other.contains(check))
            .collect();
        if checks.is_empty() {
            return None;
        }
        steps::step(format!(
            "running the {} checks the last gate failed before the gate",
            checks.len()
        ));
        let started = ctx.clock.now();
        let mut early = self
            .gate
            .recheck_early_prepass(ctx, tree, options, &open_other, excused);
        if early.failures.iter().any(counts) {
            let mut seen = open_other;
            seen.extend(early.outcomes.iter().map(|(check, _)| check.clone()));
            let cheap = self
                .gate
                .recheck_cheap_prepass(ctx, tree, options, &seen, excused);
            if !cheap.outcomes.is_empty() || !cheap.failures.is_empty() {
                early.absorb(cheap);
            }
            return Some(GateRun {
                run: early,
                seconds: ctx.clock.now().seconds_since(started).max(0.0),
                ..GateRun::default()
            });
        }
        let passed_early: Vec<CheckName> = early
            .outcomes
            .iter()
            .filter(|(_, outcome)| matches!(outcome, Outcome::Pass | Outcome::Flaky))
            .map(|(check, _)| check.clone())
            .collect();
        let remaining: Vec<CheckName> = checks
            .into_iter()
            .filter(|check| !passed_early.contains(check))
            .collect();
        if remaining.is_empty() {
            return None;
        }
        let mut run = self.gate.recheck(ctx, tree, &remaining, options);
        if !run.failures.iter().any(counts) {
            return None;
        }
        let mut seen = open_other;
        seen.extend(passed_early);
        seen.extend(remaining);
        let cheap = self
            .gate
            .recheck_cheap_prepass(ctx, tree, options, &seen, excused);
        if !cheap.outcomes.is_empty() || !cheap.failures.is_empty() {
            run.absorb(cheap);
        }
        Some(GateRun {
            run,
            seconds: ctx.clock.now().seconds_since(started).max(0.0),
            ..GateRun::default()
        })
    }
}
