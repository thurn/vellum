//! Gate the exact train head. Only the train journal can authorize this
//! push or settle an interrupted one. Staging receipts drive candidate cuts
//! and self-deployment, so no train push goes through the staging outbox.

use ignite_core::protocol::hub::TrainRepairTarget;
use ignite_core::protocol::tickets::{RepairTarget, Status};
use ignite_core::tipround::shared::train::{Action, Append, TrainId};

use super::possibly_fixed::Doubted;
use super::timeline::{Mode, Timeline};
use super::{
    Class, Context, Error, Exit, GateTree, LandArgs, LandedWork, Landing, Push, Reply, Request,
    RunOptions, RunStage, Stop, TicketTree, base, by_verdict, error_reply, failed_gate, line,
    nothing_to_land, render, short, steps, stop, stopped,
};
use crate::tip::train::send;

#[allow(clippy::unnecessary_box_returns, clippy::needless_pass_by_value)]
fn io(error: Error) -> Stop {
    Box::new(error_reply(&error))
}

pub(super) fn target(
    ctx: &Context,
    held: &TicketTree,
    train: TrainId,
) -> Result<TrainRepairTarget, Stop> {
    let detail = ctx.hub.ticket(&held.ticket).map_err(io)?;
    let ticket = detail.ticket;
    if let RepairTarget::Active(current) = detail.repair_target
        && current.pin.train == train
        && ticket.status == Status::InProgress
        && ticket.session == held.session
        && ticket.machine.as_ref() == Some(&ctx.machine)
        && ticket.tree.as_ref() == Some(&held.tree)
        && detail.bundle.is_empty()
    {
        return Ok(current);
    }
    Err(stop(
        Exit::Conflict,
        &[line(
            "refused",
            "This checkout no longer owns an active repair on this train.",
        )],
    ))
}

impl Landing {
    fn repair_gate(
        &self,
        ctx: &Context,
        held: &TicketTree,
        rebased: &super::Rebased,
        current: &TrainRepairTarget,
    ) -> Result<Option<super::GateRun>, Stop> {
        let reference = &ctx.config.repository.staging;
        let tree = GateTree {
            tree: held.tree.clone(),
            path: held.path.clone(),
        };
        let options = RunOptions {
            verb: "land".into(),
            class: Class::Land,
            stage: RunStage::Gate,
            rerun: false,
            ticket: Some(held.ticket.clone()),
            session: held.session.clone(),
            reserve: None,
        };
        let holder = format!("{}:{}", ctx.machine, held.ticket);
        let mut excused = crate::checks::Excused::new();
        steps::step(format!("running the gate on {reference} in {}", held.tree));
        let gate_history = std::sync::Arc::new(crate::checks::GateHistory::default());
        let pass = base::Pass {
            repair: Some(current),
            holder: &holder,
            tree: &tree,
            borrowable: false,
            rebased,
            options: &options,
            carried: None,
            earlier: None,
            onto_tip: true,
            replays: false,
            own: &std::collections::BTreeSet::new(),
            turns: None,
            set_aside: None,
            doubted: &Doubted::default(),
            history: &gate_history,
        };
        let Ok(gated) = self.gate_pass(ctx, &pass, &mut excused, None) else {
            return Ok(None);
        };
        if steps::stop_requested() {
            return Err(stopped());
        }
        self.observe_gate(&options, &gated, &excused);
        Ok(Some(gated))
    }

    pub(super) fn land_repair(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
        train: TrainId,
    ) -> Result<Reply, Stop> {
        let held = self.held_tree(ctx, true)?;
        let session = held.session.as_ref().expect("held_tree checks the session");
        steps::set_class(Class::Land);
        steps::set_ticket(&held.ticket, Some(session));
        // A repair lands on the train's integration ref, never on the release ref, so a
        // landings-only emergency holds it whatever it changes.
        self.refuse_if_frozen(ctx, &held, session, &held.ticket, false, &|| false)?;
        let mut timeline = Timeline::start(
            ctx,
            self.gate.as_ref(),
            &self.records,
            &held.ticket,
            Mode::TrainRepair(train),
        );
        let mut cause = "";
        for _ in 0..super::MAX_PASSES {
            timeline.next_pass(ctx, cause);
            let current = target(ctx, &held, train)?;
            let (tip, reference) = crate::claim::base::train_base(ctx, &current).map_err(io)?;
            // Gate scoping, digest comparisons, conflict advice and IGNITE_BASE
            // all use the integration ref in the gate's private context.
            let mut gate_ctx = ctx.clone();
            gate_ctx.config.repository.staging.clone_from(&reference);
            steps::step(format!("rebasing onto {reference} {}", short(&tip)));
            let mut rebased = Self::rebase(&gate_ctx, &held, &tip)?;
            if rebased.head == tip {
                return Err(nothing_to_land(&reference));
            }
            let mut changed = ctx.git.changed(&tip, &rebased.head).map_err(io)?;
            let formatted = self.format_changes(ctx, &held, &mut rebased, &mut changed)?;
            if let Some(reply) = by_verdict::refuse_mixed(ctx, &held.path, || Ok(changed.clone())) {
                return Err(Box::new(reply));
            }
            timeline.start_gate(ctx, &self.records);
            let Some(gated) = self.repair_gate(&gate_ctx, &held, &rebased, &current)? else {
                cause = "the train gate could not finish on this target";
                continue;
            };
            timeline.checked(&gated.run);
            if target(ctx, &held, train)? != current {
                cause = "the assigned train repair changed during the gate";
                continue;
            }
            if !gated.run.passed() {
                let failed = failed_gate(&reference, &rebased, &gated, &held.path, false);
                let failed = timeline.onto(ctx.clock.now(), failed, gated.seconds);
                return Err(Box::new(match formatted {
                    Some(done) => done.onto(failed),
                    None => failed,
                }));
            }
            let (commits, note) = self.repair_range(ctx, &held, args, &tip, &rebased.head)?;
            let heard =
                self.refuse_if_frozen(ctx, &held, session, &held.ticket, true, &|| false)?;
            let gate_s = gated.seconds;
            let touched_families = Some(gated.run.touched_families.iter().cloned().collect());
            let request = Append {
                reference: reference.clone(),
                target: current,
                ticket: held.ticket.clone(),
                session: session.clone(),
                tree: held.tree.clone(),
                work: LandedWork {
                    commits,
                    files: changed,
                    note,
                    displaced_catches: gated.displaced_catches,
                    emergency_heard: Some(heard),
                    ..LandedWork::default()
                },
                touched_families,
            };
            if !steps::refuse_stop(&format!("its push to {reference} has begun")) {
                return Err(stopped());
            }
            let _critical = steps::critical();
            if !publish(ctx, &held, &request)? {
                steps::allow_stop();
                cause = "the assigned train repair changed before publication";
                continue;
            }
            self.records.forget_progress(&held.ticket);
            let settled =
                self.free_after_push(ctx, req, &held, &rebased.head, "ticket closed".into());
            let reply = success(&reference, &rebased.head, settled);
            let reply = timeline.onto(ctx.clock.now(), reply, gate_s);
            return Ok(match formatted {
                Some(done) => done.onto(reply),
                None => reply,
            });
        }
        Err(stop(
            Exit::Conflict,
            &[line("failed", "The train kept changing during the gate.")],
        ))
    }

    fn repair_range(
        &self,
        ctx: &Context,
        held: &TicketTree,
        args: &LandArgs,
        tip: &super::Commit,
        commit: &super::Commit,
    ) -> Result<(Vec<super::Commit>, String), Stop> {
        let note = match &args.note {
            Some(note) => note.clone(),
            None => self
                .trees
                .subjects(&held.path, tip, commit)
                .map_err(io)?
                .join("\n"),
        };
        let commits = self.trees.commits(&held.path, tip, commit).map_err(io)?;
        if commits.last() != Some(commit) || crate::manifests::candidate_policy_changed(ctx) {
            return Err(stop(
                Exit::Conflict,
                &[line("refused", "The gated range or train policy changed.")],
            ));
        }
        Ok((commits, note))
    }
}

/// Only a competing repair *before* authorization can start another pass.
/// After a committed intent, even a lost Git reply requires an observation.
fn publish(ctx: &Context, checkout: &TicketTree, request: &Append) -> Result<bool, Stop> {
    let pin = &request.target.pin;
    let head = request.work.commits.last().expect("checked repair range");
    let (_, grant) = match send(ctx, Action::Append(Box::new(request.clone()))) {
        Err(Error::Conflict(_)) if target(ctx, checkout, pin.train)? != request.target => {
            return Ok(false);
        }
        other => other.map_err(io)?,
    };
    let lease = grant
        .lease
        .filter(|l| l.pin == *pin && l.writer == ctx.machine && l.expires_at > ctx.clock.now())
        .ok_or_else(|| {
            io(Error::Conflict(
                "No live train lease for this checkout".into(),
            ))
        })?;
    let effect = grant
        .effect
        .filter(|e| {
            e.intent.target == *head
                && e.intent.expected_ref.as_ref() == Some(&pin.head)
                && e.repair.as_deref() == Some(request)
                && (!grant.push_authorized || e.intent.lease == lease)
        })
        .ok_or_else(|| {
            io(Error::Conflict(
                "The train intent does not match the gate".into(),
            ))
        })?;
    let mut failure = None;
    if grant.push_authorized {
        steps::step(format!("pushing {} to {}", short(head), request.reference));
        failure = match ctx
            .git
            .push_expected(&checkout.path, head, &request.reference, &pin.head)
        {
            Ok(Push::Pushed { .. }) => None,
            Ok(Push::Rejected { reason }) => Some(Error::Conflict(reason)),
            Err(error) => Some(error),
        };
    }
    let observed = ctx.git.tip(&request.reference).map_err(io)?;
    let (_, result) = send(
        ctx,
        Action::Observed {
            lease,
            effect: effect.intent.id(),
            remote: Some(observed.clone()),
        },
    )
    .map_err(io)?;
    if observed != *head
        || !result
            .effect
            .is_some_and(|e| e.intent == effect.intent && e.finalized_at.is_some())
    {
        return Err(io(failure.unwrap_or_else(|| {
            Error::Conflict("The repair push is awaiting confirmation".into())
        })));
    }
    Ok(true)
}

fn success(reference: &str, commit: &super::Commit, settled: super::Settled) -> Reply {
    let mut lines = vec![line(
        "landed",
        format!(
            "{} on {reference}; {}; {}",
            short(commit),
            settled.closed,
            settled.released
        ),
    )];
    lines.extend(settled.problems);
    lines.push(line(
        "next",
        "The hub queued this repair for staging. Do not use this tree again.",
    ));
    Reply::text(Exit::Success, render(&lines))
}
