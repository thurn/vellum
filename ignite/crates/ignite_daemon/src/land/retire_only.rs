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
use super::replies::{failed_gate, nothing_to_land};
use super::{Landing, Stop, line, short, stop};
use crate::checks::verbs::render;
use crate::checks::{CheckRun, Excused, RunOptions};
use crate::claim::off_checks::{Held, Settled};
use crate::server::{Context, error_reply};
use crate::steps;

impl Landing {
    /// Verify held checks against staging without manufacturing a landing.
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
        let tip = ctx.git.tip(&staging).map_err(io)?;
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
        let pass = super::base::Pass {
            repair: None,
            holder: &holder,
            tree: &tree,
            borrowable: false,
            rebased: &at,
            options: &options,
            carried: None,
            earlier: None,
            onto_tip: true,
            own: off.open(),
        };
        steps::step(format!("running the gate in {}", held.tree));
        let mut excused = Excused::new();
        let Ok(gated) = self.gate_pass(ctx, &pass, &mut excused) else {
            return Err(stop(
                Exit::Conflict,
                &[
                    line("failed", format!("{staging} moved during the gate")),
                    line("next", "run ignite land again"),
                ],
            ));
        };
        if steps::stop_requested() {
            return Err(super::stopped());
        }
        if !gated.run.passed() {
            return Err(Box::new(failed_gate(&staging, &at, &gated, &held.path)));
        }
        off.note(&gated.run);
        off.note_known(&gated, &ticket);
        let settled = off.settle(&ticket)?;
        finish_staging(ctx, args, ticket, session, &tip, &settled, gated.run)
    }
}

fn finish_staging(
    ctx: &Context,
    args: &LandArgs,
    ticket: TicketId,
    session: SessionId,
    tip: &Commit,
    settled: &Settled,
    run: CheckRun,
) -> Result<Reply, Stop> {
    let io = |e: Error| Box::new(error_reply(&e));
    let staging = &ctx.config.repository.staging;
    let note = args
        .note
        .clone()
        .unwrap_or_else(|| "deleted before this landing".to_owned());
    let mut lines = Vec::new();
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
    if !settled.still_failing.is_empty() {
        return Err(stop(
            Exit::CheckFailed,
            &[line(
                "failed",
                "held checks still fail on staging. Fix them and run ignite land again",
            )],
        ));
    }
    if !settled.switch_on.is_empty() {
        if ctx.git.tip(staging).map_err(io)? != *tip {
            return Err(stop(
                Exit::Conflict,
                &[line(
                    "next",
                    format!("{staging} moved. Run ignite land again"),
                )],
            ));
        }
        let proof = ignite_core::protocol::hub::RegressionRestore {
            ticket,
            session,
            staging: tip.clone(),
            passes: run
                .passed_keys
                .into_iter()
                .filter(|key| settled.switch_on.contains(&key.check))
                .collect(),
        };
        ctx.hub.restore_regressions(&proof).map_err(io)?;
        for check in &settled.switch_on {
            lines.push(line(
                "restored",
                format!("{check} passed on {staging} {}", short(tip)),
            ));
        }
    }
    lines.push(line("next", "run ignite close -m \"<reason>\""));
    Ok(Reply::text(Exit::Success, render(&lines)))
}
