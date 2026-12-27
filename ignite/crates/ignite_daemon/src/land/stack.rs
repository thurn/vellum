//! Gate an immutable commit away from its author. A handoff never
//! updates the author's worktree while a successor could be editing it.
use super::{
    Commit, Context, Error, Exit, GateTree, LandArgs, LandTrees, Landing, Reply, Request, Stop,
    TicketTree, error_reply, line, steps, stop,
};
use crate::trees::continuation::{Lease, Phase, Stack};
use ignite_core::protocol::hub::{StackAction, StackReply, StackRequest};
use ignite_core::protocol::tickets::Status;
use ignite_git::stack::{clean, replay, resume, start};
use std::fmt::Write;

struct Spare<'a>(&'a dyn LandTrees, GateTree);
impl Drop for Spare<'_> {
    fn drop(&mut self) {
        if let Err(e) = self.0.release_landing(&self.1.tree, None) {
            eprintln!("ignite could not release {}. {e}", self.1.tree);
        }
    }
}

#[allow(clippy::unnecessary_box_returns, clippy::needless_pass_by_value)]
fn io(e: Error) -> Stop {
    Box::new(error_reply(&e))
}
#[allow(clippy::unnecessary_box_returns)]
fn refuse(reason: impl Into<String>) -> Stop {
    stop(Exit::Conflict, &[line("refused", reason)])
}

// The hub's answer, or `None` when it no longer has this stack (see `unstack`).
fn ask(ctx: &Context, s: &Stack, action: StackAction) -> Result<Option<StackReply>, Stop> {
    if ctx.session.as_ref() != Some(&s.request.session)
        || ctx.tree.as_ref() != Some(&s.request.tree)
        || ctx.machine != s.request.machine
    {
        return Err(refuse("This stack belongs to a different worker or tree."));
    }
    let report = ctx
        .hub
        .stack(&StackRequest {
            action,
            ..s.request.clone()
        })
        .map_err(io)?;
    if report.gone {
        return Ok(None);
    }
    if report.child.as_ref() != Some(&s.child) {
        return Err(refuse("The successor changed at the hub."));
    }
    Ok(Some(report))
}

fn status(ctx: &Context, s: &Stack, action: StackAction) -> Result<StackReply, Stop> {
    ask(ctx, s, action)?.ok_or_else(|| {
        refuse("The hub no longer has this stack. Run ignite sync to get the checkout back.")
    })
}

impl Landing {
    fn local(&self, ctx: &Context) -> Result<Lease, Stop> {
        ctx.tree
            .as_ref()
            .map(|tree| self.trees.continuation(tree))
            .transpose()
            .map(Option::unwrap_or_default)
            .map_err(io)
    }

    pub(super) fn stacked_or_regular(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
    ) -> Result<Reply, Stop> {
        let lease = self.local(ctx)?;
        if let Some(target) = lease.repair {
            if args.asynchronous || lease.bundle || lease.stack.is_some() {
                return Err(refuse("Land a train repair on its own with ignite land."));
            }
            if args.preflight {
                return self.preflight(ctx, true);
            }
            self.check_toolchain(ctx, true)?;
            return self.land_repair(ctx, req, args, target.pin.train);
        }
        if args.preflight {
            return self.preflight(ctx, false);
        }
        let Some(mut s) = lease.stack else {
            if !args.asynchronous {
                self.check_toolchain(ctx, false)?;
                return self.land_in_mode(ctx, req, args);
            }
            if !ctx.config.pool.adaptive_dispatch {
                return Err(refuse("Asynchronous landing requires adaptive dispatch."));
            }
            return self.begin(ctx, req, args, lease.bundle);
        };
        let held = self.checkout(ctx, &s)?;
        let Some(report) = ask(ctx, &s, StackAction::Inspect)? else {
            return self.unstack(ctx, &held, &s, req.pid);
        };
        if let Some(published) = report.published {
            // An interrupted asynchronous request can be replayed after
            // its receipt. It must never land the next ticket instead.
            if !args.asynchronous && s.phase == Phase::Ready {
                self.catch_up(&held, &mut s, published)?;
                self.check_toolchain(ctx, false)?;
                return self.land_in_mode(ctx, req, args);
            }
            if s.phase != Phase::Ready {
                return Ok(handoff(&s, &published));
            }
            return Err(refuse(
                "Finish the current successor with ordinary ignite land.",
            ));
        }
        match s.phase {
            Phase::Repair => {
                let at = clean(&held.path, &s.parent_branch).map_err(io)?;
                let spare = self.spare(&s.request.parent, &at)?;
                self.gate_parent(ctx, req, args, s, spare)
            }
            Phase::Starting | Phase::Running if args.asynchronous && !report.paused => {
                let spare = self.spare(&s.request.parent, &s.request.commit)?;
                if s.phase == Phase::Starting {
                    self.open_child(ctx, &held, &mut s, lease.bundle)?;
                }
                self.gate_parent(ctx, req, args, s, spare)
            }
            _ => Err(refuse(
                "Commit edits on the child and run ignite sync before continuing.",
            )),
        }
    }

    fn begin(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
        bundle: bool,
    ) -> Result<Reply, Stop> {
        let held = self.held_tree(ctx, true)?;
        self.refuse_stacked_toolchain(ctx, &held)?;
        let leased_at = self.trees.lease_stamp(&held.tree).map_err(io)?;
        let parent_branch = held
            .branch
            .clone()
            .ok_or_else(|| refuse("The parent needs a local branch."))?;
        let at = clean(&held.path, &parent_branch).map_err(io)?;
        let tip = ctx.git.tip(&ctx.config.repository.staging).map_err(io)?;
        let base = ctx.git.merge_base(&held.path, &at, &tip).map_err(io)?;
        if at == base || self.records.get(&held.ticket).map_err(io)?.is_some() {
            return Err(refuse(
                "The parent needs unlanded commits and no pending push.",
            ));
        }
        let changed = ctx.git.changed(&base, &at).map_err(io)?;
        if let Some(refused) = super::by_verdict::refuse_mixed(ctx, &held.path, || Ok(changed)) {
            return Err(Box::new(refused));
        }
        let spare = self.spare(&held.ticket, &at)?;
        let request = StackRequest {
            machine: ctx.machine.clone(),
            session: held
                .session
                .clone()
                .ok_or_else(|| refuse("No current worker."))?,
            tree: held.tree.clone(),
            parent: held.ticket.clone(),
            commit: at.clone(),
            action: StackAction::Begin,
            pressure: self.trees.dispatch_pressure().map_err(io)?,
        };
        let report = ctx.hub.stack(&request).map_err(io)?;
        if report.paused || report.published.is_some() {
            return Err(refuse("This parent already has a handoff."));
        }
        let child = report
            .child
            .ok_or_else(|| refuse("The hub named no successor."))?;
        let child_branch = format!("codex/stack/{}/{child}/{at}", held.ticket);
        let mut s = Stack {
            leased_at,
            request,
            parent_branch,
            child,
            child_branch,
            base: at,
            phase: Phase::Starting,
        };
        self.trees.transfer(&held.ticket, &s, bundle).map_err(io)?;
        self.open_child(ctx, &held, &mut s, bundle)?;
        self.gate_parent(ctx, req, args, s, spare)
    }

    fn spare(&self, parent: &ignite_core::ids::TicketId, at: &Commit) -> Result<Spare<'_>, Stop> {
        self.trees
            .lease_landing(&format!("stack:{parent}"), at)
            .map_err(io)?
            .map(|tree| Spare(self.trees.as_ref(), tree))
            .ok_or_else(|| {
                refuse("No separate landing checkout is free. Retry later or land normally.")
            })
    }

    fn open_child(
        &self,
        ctx: &Context,
        held: &TicketTree,
        s: &mut Stack,
        bundle: bool,
    ) -> Result<(), Stop> {
        let report = status(ctx, s, StackAction::Ready)?;
        if report.published.is_some() || report.paused {
            return Err(refuse("This successor is no longer available."));
        }
        if self.trees.branch(&held.path).map_err(io)?.as_ref() != Some(&s.child_branch) {
            start(
                &held.path,
                &s.parent_branch,
                &s.child_branch,
                &s.request.commit,
            )
            .map_err(io)?;
        }
        s.phase = Phase::Running;
        self.trees.transfer(&held.ticket, s, bundle).map_err(io)
    }

    fn gate_parent(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
        mut s: Stack,
        spare: Spare<'_>,
    ) -> Result<Reply, Stop> {
        let parent = TicketTree {
            ticket: s.request.parent.clone(),
            tree: spare.1.tree.clone(),
            path: spare.1.path.clone(),
            session: Some(s.request.session.clone()),
            branch: None,
        };
        if s.phase == Phase::Running {
            steps::step(format!(
                "{} is ready on {}. Run ignite brief.",
                s.child, s.child_branch
            ));
        }
        self.refuse_stacked_toolchain(ctx, &parent)?;
        // Use the ordinary exact gate in the detached landing tree. It
        // owns its own index, rebase, format, and push recovery record.
        let gate = self.land_at(ctx, req, args, &parent);
        drop(spare);
        match gate {
            Ok(mut reply) => {
                if let Ok(report) = status(ctx, &s, StackAction::Inspect)
                    && let Some(published) = report.published
                {
                    let _ = write!(reply.text, "\n{}", handoff(&s, &published).text);
                } else {
                    reply
                        .text
                        .push_str("\nRun ignite sync after the hub confirms the parent.");
                }
                Ok(reply)
            }
            Err(mut reply) => {
                if s.phase == Phase::Running {
                    s.phase = Phase::Paused;
                    self.trees
                        .transfer(&s.child, &s, self.local(ctx)?.bundle)
                        .map_err(io)?;
                }
                if self.records.get(&s.request.parent).map_err(io)?.is_none()
                    && let Ok(report) = status(ctx, &s, StackAction::Pause)
                    && report.paused
                {
                    let _ = write!(
                        reply.text,
                        "\nSpeculation stopped. Discarded CPU {:.2}s. Saved wait {:.2}s.",
                        report.discarded_cpu_s, report.wait_saved_s
                    );
                }
                reply.text.push_str("\nAll edits are preserved. Commit them locally and run ignite sync to recover the parent.");
                Err(reply)
            }
        }
    }

    fn checkout(&self, ctx: &Context, s: &Stack) -> Result<TicketTree, Stop> {
        let held = self
            .trees
            .ticket_tree(&s.request.tree)
            .map_err(io)?
            .ok_or_else(|| refuse("This checkout is no longer leased."))?;
        if self.trees.lease_stamp(&held.tree).map_err(io)? != s.leased_at
            || held.session != ctx.session
            || !(held.ticket == s.child || held.ticket == s.request.parent)
        {
            return Err(refuse("Another worker now owns this checkout."));
        }
        Ok(held)
    }

    pub(super) fn sync_stack(
        &self,
        ctx: &Context,
        caller: Option<u32>,
    ) -> Result<Option<Reply>, Stop> {
        let lease = self.local(ctx)?;
        if let Some(target) = lease.repair {
            let mut current = ctx.clone();
            crate::manifests::refresh_tip_policy(&mut current);
            let held = self.held_tree(ctx, false)?;
            let target = super::train::target(&current, &held, target.pin.train)?;
            let (tip, name) = crate::claim::base::train_base(&current, &target).map_err(io)?;
            current.config.repository.staging.clone_from(&name);
            return Self::sync_onto(&current, &held, &tip, &name).map(Some);
        }
        let Some(mut s) = lease.stack else {
            return Ok(None);
        };
        let held = self.checkout(ctx, &s)?;
        self.deliver_pending(ctx, |_, _| {}, || self.trees.dispatch_pressure());
        if self.records.get(&s.request.parent).map_err(io)?.is_some() {
            return Err(refuse(
                "The parent still has an unconfirmed push. Retry ignite sync later.",
            ));
        }
        let Some(report) = ask(ctx, &s, StackAction::Inspect)? else {
            return self.unstack(ctx, &held, &s, caller).map(Some);
        };
        if let Some(published) = report.published {
            self.catch_up(&held, &mut s, published)?;
            return Ok(Some(Reply::text(
                Exit::Success,
                format!(
                    "{} is ready on {}. Run ignite brief.",
                    s.child, s.child_branch
                ),
            )));
        }
        if s.phase == Phase::Starting {
            self.open_child(ctx, &held, &mut s, lease.bundle)?;
            return self.sync_stack(ctx, caller);
        }
        status(ctx, &s, StackAction::Pause)?;
        let branch = self.trees.branch(&held.path).map_err(io)?;
        if branch.as_ref() != Some(&s.parent_branch) {
            resume(&held.path, &s.child_branch, &s.parent_branch).map_err(io)?;
        }
        s.phase = Phase::Repair;
        self.trees
            .transfer(&held.ticket, &s, lease.bundle)
            .map_err(io)?;
        Ok(Some(Reply::text(
            Exit::Success,
            format!(
                "Repair {} on {} and run ignite land. Its successor remains on {}.",
                s.request.parent, s.parent_branch, s.child_branch
            ),
        )))
    }

    /// Gives the checkout back when the hub no longer has the stack: the parent was released
    /// or closed at the hub, or it landed after its successor was closed or reassigned. Until
    /// this existed, the tree stayed a stack lease that every verb refused.
    ///
    /// When the session still holds the parent or the successor at the hub, the tree becomes
    /// an ordinary lease of that ticket on its branch, and the other branch stays in the
    /// checkout. When it holds neither, both branches are saved to their tickets' saved
    /// branches and the tree is freed. Neither path discards a commit or an edit: switching
    /// branches needs a clean checkout, and the save takes uncommitted edits with it.
    fn unstack(
        &self,
        ctx: &Context,
        held: &TicketTree,
        s: &Stack,
        caller: Option<u32>,
    ) -> Result<Reply, Stop> {
        let session = s.request.session.as_str();
        let mut kept = None;
        for (ticket, branch) in [
            (&s.child, &s.child_branch),
            (&s.request.parent, &s.parent_branch),
        ] {
            let detail = ctx.hub.ticket(ticket).map_err(io)?.ticket;
            if detail.status == Status::InProgress && detail.assignee.as_deref() == Some(session) {
                kept = Some((ticket, branch));
                break;
            }
        }
        let parent = &s.request.parent;
        let Some((ticket, branch)) = kept else {
            let saved = self.trees.save_stack(s, &held.path).map_err(io)?;
            let park = ctx.git.tip(&ctx.config.repository.staging).map_err(io)?;
            self.trees
                .release_ticket(&held.tree, &park, caller)
                .map_err(io)?;
            return Ok(Reply::text(
                Exit::Success,
                format!(
                    "The hub no longer has the stack of {parent}, and you hold neither {parent} nor {}. Their work is saved as {}, and {} is free.",
                    s.child,
                    saved.join(" and "),
                    held.tree
                ),
            ));
        };
        let current = self
            .trees
            .branch(&held.path)
            .map_err(io)?
            .ok_or_else(|| refuse(format!("Check out {branch}, then run ignite sync.")))?;
        if &current != branch {
            resume(&held.path, &current, branch).map_err(io)?;
        }
        self.trees.end_stack(s, ticket, branch).map_err(io)?;
        let (other, other_branch) = if ticket == parent {
            (&s.child, &s.child_branch)
        } else {
            (parent, &s.parent_branch)
        };
        Ok(Reply::text(
            Exit::Success,
            format!(
                "The hub no longer has the stack of {parent}. {ticket} is now an ordinary lease on {branch}, and the work of {other} stays on the local branch {other_branch}."
            ),
        ))
    }

    fn catch_up(&self, held: &TicketTree, s: &mut Stack, published: Commit) -> Result<(), Stop> {
        if self.trees.branch(&held.path).map_err(io)?.as_ref() == Some(&s.parent_branch) {
            resume(&held.path, &s.parent_branch, &s.child_branch).map_err(io)?;
        }
        replay(&held.path, &s.child_branch, &s.base, &published).map_err(io)?;
        s.phase = Phase::Ready;
        s.base = published;
        self.trees.transfer(&held.ticket, s, false).map_err(io)
    }

    pub(super) fn verify_stack(
        &self,
        ctx: &Context,
        held: &TicketTree,
        s: &Stack,
    ) -> Result<(), Stop> {
        if self.trees.lease_stamp(&s.request.tree).map_err(io)? != s.leased_at {
            return Err(refuse("The checkout was reassigned during the gate."));
        }
        let report = status(ctx, s, StackAction::Inspect)?;
        if held.ticket == s.child
            && s.phase == Phase::Ready
            && report.published.as_ref() == Some(&s.base)
        {
            return Ok(());
        }
        if held.ticket == s.request.parent
            && held.tree != s.request.tree
            && report.published.is_none()
            && (s.phase == Phase::Repair || s.phase == Phase::Running && !report.paused)
        {
            return Ok(());
        }
        Err(refuse(
            "The parent or its successor changed during the gate. Run ignite sync.",
        ))
    }
}

fn handoff(s: &Stack, published: &Commit) -> Reply {
    Reply::text(
        Exit::Success,
        format!(
            "{} landed at {published}. Commit local edits on {} and run ignite sync to continue {}.",
            s.request.parent, s.child_branch, s.child
        ),
    )
}
