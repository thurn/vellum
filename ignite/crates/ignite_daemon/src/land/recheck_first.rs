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
//!
//! The express lane is left out: it runs a fixed list of commands, which cannot be named or
//! run one check at a time.
//!
//! [`LandGate::recheck`]: super::env::LandGate::recheck

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::IncompleteReason;
use ignite_store::local::land_refusals;

use super::Landing;
use super::env::{CheckVerdict, GateTree};
use super::replies::failure_is_yours;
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
    /// Records what `gated`, the gate of `ticket` on `head`, says for its next landing: the
    /// checks it failed when it refused the change for its own failures, or nothing once it
    /// passed. Any other refusal keeps what was recorded.
    pub(super) fn note_gate(
        &self,
        ctx: &Context,
        ticket: &TicketId,
        head: &Commit,
        gated: &GateRun,
    ) {
        if !gated.run.passed() {
            self.forget_lost_passes(ticket);
        }
        let Some(db) = &self.emergency_db else {
            return;
        };
        let conn = db.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // A refusal without a comparison may be wrong, so the next landing must reach the
        // comparison and not be refused here first.
        let written = if gated.run.passed() || gated.not_compared {
            land_refusals::forget(&conn, ticket.as_str())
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
                return;
            }
            let at = ctx.clock.now().millis();
            land_refusals::record(
                &conn,
                ticket.as_str(),
                &checks.join("\n"),
                head.as_str(),
                at,
            )
        } else {
            return;
        };
        if let Err(error) = written {
            eprintln!("ignite: the gate's failures of {ticket} were not recorded: {error}");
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
        }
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
        // Without the hub's open regressions, a failure staging caused cannot be told from the
        // change's, so the full gate decides.
        let regressions = ctx.hub.open_regressions().ok()?;
        let checks: Vec<CheckName> = checks
            .lines()
            .filter_map(|name| name.parse().ok())
            .filter(|check| !excused.contains_key(check))
            .filter(|check| {
                !regressions
                    .iter()
                    .any(|open| open.check == *check && open.ticket != *ticket)
            })
            .collect();
        if checks.is_empty() {
            return None;
        }
        steps::step(format!(
            "running the {} checks the last gate failed before the gate",
            checks.len()
        ));
        let started = ctx.clock.now();
        let run = self.gate.recheck(ctx, tree, &checks, options);
        if !run.failures.iter().any(counts) {
            return None;
        }
        Some(GateRun {
            run,
            seconds: ctx.clock.now().seconds_since(started).max(0.0),
            ..GateRun::default()
        })
    }
}
