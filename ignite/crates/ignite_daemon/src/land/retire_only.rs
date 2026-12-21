//! A landing with nothing to push can prove repairs or retire a deleted check.
//!
//! `ignite land --retire-check <check>` normally retires the check with the landing that deletes
//! it. A worker on a ticket to restore a disabled check whose deletion already reached `staging`
//! has no commit to land: its branch holds nothing, or only a change that `staging` holds
//! already. The landing used to end with "nothing to land", the retirement never ran, and
//! `ignite close` refused while the check stayed switched off. Only a justiciar, with
//! `--allow-off-checks`, could close the ticket.
//!
//! Such a landing now runs the gate's listing at the tip, as a landing with commits does, and
//! settles the retirement the same way (see [`crate::claim::off_checks::Held::settle`]). The hub
//! records the tip's listing as the evidence and keeps the check switched off until a verified
//! tip that follows confirms the deletion (`POST /regressions/retire` with `listed_at`).

use ignite_core::ids::{Commit, SessionId, TicketId};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{RegressionRetire, RunStage};
use ignite_core::traits::Error;

use super::args::LandArgs;
use super::env::{GateTree, TicketTree};
use super::passes::Passed;
use super::replies::{failed_gate, nothing_to_land};
use super::{Landing, MAX_PASSES, Stop, line, short, stop};
use crate::checks::verbs::render;
use crate::checks::{CheckRun, Excused, RunOptions};
use crate::claim::off_checks::{Held, Settled};
use crate::server::{Context, error_reply};
use crate::steps;

impl Landing {
    /// Verify held checks against staging without manufacturing a landing.
    ///
    /// Loops like a normal landing when `staging` advances while the gate runs, carrying over
    /// passing families whose inputs the new commits did not touch so unrelated landings do not
    /// discard a verification-only gate's results.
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
        let io = |e: Error| Box::new(error_reply(&e));
        let ticket = held.ticket.clone();
        let session = held.session.clone().ok_or_else(|| {
            stop(
                Exit::Conflict,
                &[line("conflict", "no session holds the ticket")],
            )
        })?;
        // Retiring changes no source, so it is never an Ignite-only landing.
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
        let holder = format!("{}:{ticket}", ctx.machine);
        let mut last_passed: Option<Passed> = None;
        for _ in 0..MAX_PASSES {
            let Some((tip, gated)) = self.gate_staging_pass(
                ctx,
                &staging,
                held,
                off,
                &options,
                &tree,
                &holder,
                &mut last_passed,
            )?
            else {
                continue;
            };
            off.note(&gated.run);
            off.note_known(&gated, &ticket);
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
            if !settled.switch_on.is_empty() && ctx.git.tip(&staging).map_err(io)? != tip {
                last_passed = Some(Passed::new(tip, Vec::new(), gated));
                continue;
            }
            match finish_staging(ctx, args, &ticket, &session, &tip, &settled, &gated.run) {
                Ok(reply) => return Ok(reply),
                Err(FinishError::Moved) => {
                    last_passed = Some(Passed::new(tip, Vec::new(), gated));
                }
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

    #[allow(clippy::too_many_arguments)]
    fn gate_staging_pass(
        &self,
        ctx: &Context,
        staging: &str,
        held: &TicketTree,
        off: &Held,
        options: &RunOptions,
        tree: &GateTree,
        holder: &str,
        last_passed: &mut Option<Passed>,
    ) -> Result<Option<(Commit, crate::checks::GateRun)>, Stop> {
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
        let carried = match last_passed {
            Some(earlier) => earlier.carried(ctx, &at.head, &[], None).map_err(io)?,
            None => None,
        };
        let pass = super::base::Pass {
            repair: None,
            holder,
            tree,
            borrowable: false,
            rebased: &at,
            options,
            carried: carried.as_ref(),
            earlier: last_passed.as_ref(),
            onto_tip: true,
            own: off.open(),
        };
        steps::step(format!("running the gate in {}", held.tree));
        let mut excused = Excused::new();
        let gated = match self.gate_pass(ctx, &pass, &mut excused) {
            Ok(gated) => gated,
            Err(moved) => {
                *last_passed = super::base::partial_passed(&at.head, &[], *moved.partial)
                    .or(last_passed.take());
                return Ok(None);
            }
        };
        if steps::stop_requested() {
            return Err(super::stopped());
        }
        if !gated.run.passed() {
            return Err(Box::new(failed_gate(staging, &at, &gated, &held.path)));
        }
        Ok(Some((tip, gated)))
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
            Err(Error::Conflict(_)) if ctx.git.tip(staging).map_err(io)? != *tip => {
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
