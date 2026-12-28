//! A landing with nothing to push can prove repairs or retire a deleted check.
//!
//! `ignite land --retire-check <check>` normally retires the check with the landing that deletes
//! it. A worker on a ticket to restore a disabled check whose fix or deletion already reached
//! `staging` has no commit to land: its branch holds nothing, or only a change that `staging`
//! holds already.
//!
//! Such a landing judges only the ticket's held switched-off checks, their required builds, and
//! authoritative listings of the families needed for explicit retirements at the staging tip,
//! without running unrelated families. It sends a passing run's staging commit to the hub even
//! when `staging` advanced meanwhile, and rebases onto the new tip only if the hub rejects that
//! staging commit as unaccepted or stale.

use ignite_core::ids::{Commit, SessionId, TicketId};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{RegressionRetire, RunStage};
use ignite_core::traits::Error;

use super::args::LandArgs;
use super::env::{GateTree, TicketTree};
use super::replies::{failed_gate, nothing_to_land};
use super::{Landing, MAX_PASSES, Stop, line, short, stop};
use crate::checks::verbs::render;
use crate::checks::{CheckRun, GateRun, RunOptions};
use crate::claim::off_checks::{Held, Settled};
use crate::server::{Context, error_reply};
use crate::steps;

impl Landing {
    /// Verify held checks against staging without manufacturing a landing.
    ///
    /// Sends the passing run's staging commit to the hub even when `staging` moved during the
    /// gate. Loops only if the hub rejects that staging commit as unaccepted or stale, rebasing
    /// onto the new tip and revalidating only the held checks and retirement families there.
    pub(super) fn settle_without_commits(
        &self,
        ctx: &Context,
        args: &LandArgs,
        held: &TicketTree,
        off: &mut Held,
    ) -> Result<Reply, Stop> {
        let staging = ctx.config.repository.staging.clone();
        if !off.any() {
            return Err(nothing_to_land(&staging));
        }
        let ticket = held.ticket.clone();
        let session = held.session.clone().ok_or_else(|| {
            stop(
                Exit::Conflict,
                &[line("conflict", "no session holds the ticket")],
            )
        })?;
        // Retiring or restoring changes no source, so it is never an Ignite-only landing.
        self.refuse_if_frozen(ctx, held, &session, &ticket, false, &|| false)?;
        let options = RunOptions {
            verb: "land".to_owned(),
            class: Class::Land,
            stage: RunStage::Gate,
            rerun: false,
            ticket: Some(ticket.clone()),
            session: Some(session.clone()),
            reserve: None,
        };
        let tree = GateTree {
            tree: held.tree.clone(),
            path: held.path.clone(),
        };
        for _ in 0..MAX_PASSES {
            let (tip, run) = self.gate_staging_pass(ctx, &staging, held, off, &options, &tree)?;
            off.note_fresh(&run);
            let settled = off.settle(&ticket)?;
            if !settled.still_failing.is_empty() {
                return Err(stop(
                    Exit::CheckFailed,
                    &[line(
                        "failed",
                        "held checks still fail on staging. Fix them and run ignite land again",
                    )],
                ));
            }
            match finish_staging(ctx, args, &ticket, &session, &tip, &settled, &run) {
                Ok(reply) => return Ok(reply),
                Err(FinishError::Moved) => {}
                Err(FinishError::Stop(stop)) => return Err(stop),
            }
        }
        Err(stop(
            Exit::Conflict,
            &[
                line(
                    "failed",
                    format!("{staging} kept moving after {MAX_PASSES} passes"),
                ),
                line("next", "run ignite land again"),
            ],
        ))
    }

    /// Lists whole each family of a check the landing retires that its gate did not list whole.
    /// A gate lists only the edited files of a family that is costly to list (see
    /// `crate::checks`), which cannot show that a check is gone. A listing that fails adds
    /// nothing, and the landing then refuses the retirement.
    pub(super) fn list_retired(
        &self,
        ctx: &Context,
        held: &TicketTree,
        off: &mut Held,
        options: &RunOptions,
    ) {
        let families = off.unlisted_retirements();
        if families.is_empty() {
            return;
        }
        steps::step(format!(
            "listing {} to confirm the retired checks are gone",
            families.join(", ")
        ));
        let tree = GateTree {
            tree: held.tree.clone(),
            path: held.path.clone(),
        };
        let run = self
            .gate
            .verify_held(ctx, &tree, &[], &families, options, None);
        off.note_listings(&run);
    }

    fn gate_staging_pass(
        &self,
        ctx: &Context,
        staging: &str,
        held: &TicketTree,
        off: &Held,
        options: &RunOptions,
        tree: &GateTree,
    ) -> Result<(Commit, CheckRun), Stop> {
        let io = |e: Error| Box::new(error_reply(&e));
        let tip = ctx.git.tip(staging).map_err(io)?;
        steps::step(format!("rebasing onto {staging} {}", short(&tip)));
        let at = Self::rebase(ctx, held, &tip)?;
        if at.head != tip {
            return Err(stop(
                Exit::Conflict,
                &[line(
                    "next",
                    "the branch has commits to land. Run ignite land again",
                )],
            ));
        }
        let restore_checks = off.checks_to_restore();
        let retire_families = off.retire_families();
        steps::step(format!("verifying held checks in {}", held.tree));
        let run =
            self.gate
                .verify_held(ctx, tree, &restore_checks, &retire_families, options, None);
        if steps::stop_requested() {
            return Err(super::stopped());
        }
        if !run.passed() {
            let gated = GateRun {
                run,
                ..GateRun::default()
            };
            return Err(Box::new(failed_gate(
                staging, &at, &gated, &held.path, false,
            )));
        }
        Ok((tip, run))
    }
}

enum FinishError {
    Moved,
    Stop(Stop),
}

fn finish_staging(
    ctx: &Context,
    args: &LandArgs,
    ticket: &TicketId,
    session: &SessionId,
    tip: &Commit,
    settled: &Settled,
    run: &CheckRun,
) -> Result<Reply, FinishError> {
    let io = |e: Error| FinishError::Stop(Box::new(error_reply(&e)));
    let staging = &ctx.config.repository.staging;
    let note = args
        .note
        .clone()
        .unwrap_or_else(|| "deleted before this landing".to_owned());
    let mut lines = Vec::new();
    if !settled.switch_on.is_empty() {
        let proof = ignite_core::protocol::hub::RegressionRestore {
            ticket: ticket.clone(),
            session: session.clone(),
            staging: tip.clone(),
            passes: run
                .passed_keys
                .iter()
                .filter(|key| settled.switch_on.contains(&key.check))
                .cloned()
                .collect(),
        };
        match ctx.hub.restore_regressions(&proof) {
            Ok(()) => {}
            Err(Error::Conflict(message))
                if is_stale_staging_conflict(&message)
                    && ctx.git.tip(staging).map_err(io)? != *tip =>
            {
                return Err(FinishError::Moved);
            }
            Err(error) => return Err(io(error)),
        }
        for check in &settled.switch_on {
            lines.push(line(
                "restored",
                format!("{check} passed on {staging} {}", short(tip)),
            ));
        }
    }
    for check in &settled.retire {
        let retire = RegressionRetire {
            check: check.clone(),
            note: note.clone(),
            listed_at: Some(tip.clone()),
        };
        ctx.hub.retire_regression(&retire).map_err(io)?;
        lines.push(line(
            "retired",
            format!(
                "{check}: {staging} {} lists its family without it",
                short(tip)
            ),
        ));
    }
    lines.push(line("next", "run ignite close -m \"<reason>\""));
    Ok(Reply::text(Exit::Success, render(&lines)))
}

fn is_stale_staging_conflict(message: &str) -> bool {
    message.contains("staging commit")
}
