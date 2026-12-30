//! Ending a held ticket: `ignite release`, `ignite close`, the stall procedure's release, and
//! freeing the tree afterwards.
//!
//! The hub can stop holding a ticket for its session without the daemon hearing of it: a ticket
//! closed by hand (`ignite ticket close`), a regression that upkeep reopens without an assignee,
//! or a ticket released or reassigned from the dashboard. The hub then refuses the session's
//! release and close. This module frees the tree anyway, after saving its work, when the hub
//! says the session no longer holds the ticket, and [`Claims::tick`] does the same for a session
//! that never tries. Until it did, a reopened regression stayed held by its old tree, and every
//! other worker's `ignite start` of it was refused as held by another session.

use std::sync::Arc;

use ignite_core::ids::{SessionId, TicketId, TreeId};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::{ClaimRecovery, ReleaseCause, ReleaseHold};
use ignite_core::protocol::returning::awaits_return;
use ignite_core::protocol::reverted::Mark;
use ignite_core::protocol::tickets::{Status, Ticket};
use ignite_core::traits::{Error, Result};
use ignite_store::local::{shown, trees as tree_rows};

use super::parse::{CloseArgs, ReleaseArgs, failure, parse_close, parse_release};
use super::{Claims, Held, ReleaseRequest, Saved, brief, lock, off_checks};
use crate::server::{Context, Verb};

/// What a release gave back.
pub(super) struct Given {
    pub saved: Saved,
    /// The reset's failure, if any.
    pub reset: Option<Error>,
    /// How the hub took the release.
    pub ended: Ended,
}

/// How the hub took a release or close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ended {
    /// The hub took it.
    Taken,
    /// The ticket had already been closed at the hub, so the hub took nothing.
    AlreadyClosed,
    /// The ticket is open but the hub no longer names the session as its holder, so the hub
    /// took nothing.
    NotHeld,
}

/// What the hub says of a ticket that this machine holds for a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AtHub {
    /// The session holds it there too.
    Held,
    Closed,
    /// It is open and has no assignee, or another session's.
    Lost,
    /// The hub released it from the session because this machine stopped reporting, and
    /// nobody has claimed it since. The machine's next heartbeat gets it back for the session
    /// or reports it lost (see `ignite_core::protocol::returning`), so until then the session
    /// keeps its tree.
    Away,
    /// The hub could not be read, which proves nothing.
    Unknown,
}

/// Formats the hub release note for a session release, appending the saved branch only when
/// work was actually saved.
pub(super) fn release_note(reason: &str, saved: &Saved) -> String {
    if saved.branch.is_empty() {
        reason.to_owned()
    } else {
        format!("{reason} Its work is saved as {}.", saved.branch)
    }
}

/// A snapshot of the ticket and tree a session currently holds, for preflight and hooks.
#[derive(Clone, Debug)]
pub struct HeldInfo {
    pub ticket: TicketId,
    pub session: SessionId,
    pub tree: TreeId,
    pub path: std::path::PathBuf,
    pub detail: Option<Ticket>,
}

impl Claims {
    /// A release drops the claim before resetting the tree. A landing frees the tree
    /// directly, so refresh the claims before deciding whether to resume a CLI worker.
    pub(crate) fn holds_claim(&self, session: &SessionId, ticket: &TicketId) -> bool {
        self.forget_released();
        lock(&self.state)
            .held
            .values()
            .any(|held| &held.session == session && &held.ticket == ticket)
    }

    /// Snapshot of the ticket and tree held by `session`, if any.
    pub fn held_for_session(&self, session: &SessionId) -> Option<HeldInfo> {
        let state = lock(&self.state);
        state
            .held
            .values()
            .find(|h| &h.session == session)
            .map(|h| HeldInfo {
                ticket: h.ticket.clone(),
                session: h.session.clone(),
                tree: h.tree.clone(),
                path: h.path.clone(),
                detail: h.brief.as_ref().map(|b| b.ticket.clone()),
            })
    }

    pub(super) fn release(&self, ctx: &Context, req: &Request) -> Reply {
        let ReleaseArgs {
            note,
            needs,
            cause,
            hold,
        } = match parse_release(req) {
            Ok(parsed) => parsed,
            Err(reply) => return reply,
        };
        let needs = match resolve_needs(&ctx.config, needs) {
            Ok(needs) => needs,
            Err(reply) => return reply,
        };
        let held = match self.held_for(req) {
            Ok(held) => held,
            Err(reply) => return reply,
        };
        if let Some(stack) = self.failed_stack(&held) {
            return self.release_stack(ctx, &held, &stack, (note, needs, cause, hold), req.pid);
        }
        let title = brief::title_of(held.brief.as_ref(), &held.ticket);
        let given = self
            .prepare_release(ctx, &held, |_| note, needs, cause)
            .and_then(|release| {
                let release = ReleaseRequest { hold, ..release };
                self.give_back(&held, release, req.pid)
            });
        match given {
            Ok(Given {
                ended: Ended::AlreadyClosed,
                reset,
                ..
            }) => brief::already_closed(&held.ticket, &held.tree, &title, reset),
            Ok(Given {
                ended: Ended::NotHeld,
                saved,
                reset,
            }) => brief::not_held(&held.ticket, &held.tree, &saved, &title, reset),
            Ok(Given {
                ended: Ended::Taken,
                saved,
                reset,
            }) => brief::released(&held.ticket, &held.tree, &saved, &title, reset),
            Err(error) => failure(&error, &format!("{} is still yours", held.ticket)),
        }
    }

    /// `ignite release` of `ticket`, which the hub holds for the cloud session `session`
    /// although no tree does: `ignite start` failed before it leased one.
    pub(crate) fn release_unleased_command(
        &self,
        ctx: &Context,
        req: &Request,
        session: &SessionId,
        ticket: &TicketId,
    ) -> Reply {
        let args = match parse_release(req) {
            Ok(parsed) => parsed,
            Err(reply) => return reply,
        };
        let needs = match resolve_needs(&ctx.config, args.needs) {
            Ok(needs) => needs,
            Err(reply) => return reply,
        };
        match self.release_unleased(ctx, session, ticket, &args.note, needs, args.hold) {
            Ok(()) => Reply::text(
                Exit::Success,
                format!(
                    "released {ticket}; no tree held it, so there is no work to save. Stop now: \
                     do not claim it or any other ticket."
                ),
            ),
            Err(error) => failure(&error, &format!("{ticket} is still yours")),
        }
    }

    /// Gives back the ticket of a cloud session whose preflight failed. `incompatible` names the
    /// calibration its container does not match, if that is why.
    pub(crate) fn release_after_preflight(
        &self,
        ctx: &Context,
        held: &HeldInfo,
        reason: &str,
        cause: ReleaseCause,
        incompatible: Option<String>,
    ) -> Result<()> {
        let why = (cause, incompatible);
        self.release_session_as(ctx, &held.session, &held.ticket, reason, why, &|| true)
            .map(|_| ())
    }

    /// Returns the hub's lease of a ticket that no tree holds, with no saved work. The cause
    /// says that the cloud environment, not the work, made the session give it back.
    pub(crate) fn release_unleased(
        &self,
        ctx: &Context,
        session: &SessionId,
        ticket: &TicketId,
        note: &str,
        needs: Option<String>,
        hold: Option<ReleaseHold>,
    ) -> Result<()> {
        self.desk.release(&ReleaseRequest {
            ticket: ticket.clone(),
            machine: ctx.machine.clone(),
            session: session.clone(),
            note: note.to_owned(),
            needs,
            saved: Saved::default(),
            cause: ReleaseCause::CloudEnvironment,
            recovery: None,
            hold,
            restoration_refused: false,
            incompatible: None,
        })
    }

    /// Gives back `session`'s ticket without saving its tree's work, and resets the tree, for
    /// `ignite pool stop --discard`. The release names no saved branch.
    pub fn release_session_unsaved(
        &self,
        ctx: &Context,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        cause: ReleaseCause,
    ) -> Result<()> {
        let held = lock(&self.state)
            .held
            .values()
            .find(|h| &h.session == session && &h.ticket == ticket)
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("{session} holds no tree for {ticket}")))?;
        let release = ReleaseRequest {
            ticket: held.ticket.clone(),
            machine: ctx.machine.clone(),
            session: held.session.clone(),
            note: reason.to_owned(),
            needs: None,
            saved: Saved::default(),
            cause,
            recovery: None,
            hold: None,
            restoration_refused: false,
            incompatible: None,
        };
        let given = self.give_back(&held, release, None)?;
        if let Some(error) = given.reset {
            eprintln!(
                "ignite: released {ticket} without its work, but {} not reset: {error}",
                held.tree
            );
        }
        Ok(())
    }

    fn check_transfer(&self, held: &Held) -> Result<()> {
        if held.branch.starts_with("stack:")
            || tree_rows::get(&lock(&self.db), held.tree.as_str())
                .map_err(|e| Error::Io(e.to_string()))?
                .is_some_and(|r| {
                    r.branch
                        .as_deref()
                        .is_some_and(crate::trees::continuation::pending)
                })
        {
            return Err(Error::Conflict(
                "Commit local edits and run ignite sync to finish the parent handoff first. \
                 After a failed parent gate, ignite release gives back both tickets."
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Saves the work before preparing the request to return its lease.
    pub(super) fn prepare_release(
        &self,
        ctx: &Context,
        held: &Held,
        note: impl FnOnce(&Saved) -> String,
        needs: Option<String>,
        cause: ReleaseCause,
    ) -> Result<ReleaseRequest> {
        self.check_transfer(held)?;
        let saved = self.trees.save(&held.tree, &held.ticket)?;
        Ok(ReleaseRequest {
            ticket: held.ticket.clone(),
            machine: ctx.machine.clone(),
            session: held.session.clone(),
            note: note(&saved),
            needs,
            saved,
            cause: self.release_cause(held, cause)?,
            recovery: None,
            hold: None,
            restoration_refused: self.close_was_refused(held),
            incompatible: None,
        })
    }

    pub(super) fn release_cause(&self, held: &Held, cause: ReleaseCause) -> Result<ReleaseCause> {
        let row = tree_rows::get(&lock(&self.db), held.tree.as_str())
            .map_err(|e| Error::Io(e.to_string()))?;
        let refused = row.is_some_and(|row| {
            row.landing_refused_by_freeze
                && row.state == tree_rows::State::Leased.as_str()
                && row.ticket.as_deref() == Some(held.ticket.as_str())
                && row.session.as_deref() == Some(held.session.as_str())
        });
        Ok(if refused && cause != ReleaseCause::AwaitTip {
            ReleaseCause::LandingFreeze
        } else {
            cause
        })
    }

    /// Returns an absent worker's claim after saving its tree. The local supervisor and
    /// handle checks apply only to a lease held here. The hub compares the ticket version
    /// in the release transaction so a later claim, even by the same session, stays held.
    pub(crate) fn recover_session(
        &self,
        ctx: &Context,
        session: &SessionId,
        ticket: &TicketId,
        reason: &str,
        still_orphaned: &dyn Fn() -> bool,
    ) -> Result<bool> {
        let held = lock(&self.state)
            .held
            .values()
            .find(|held| &held.session == session && &held.ticket == ticket)
            .cloned();
        let Some(held) = held.filter(|_| still_orphaned()) else {
            return Ok(false);
        };
        if super::is_placeholder(ticket) {
            return self.release_session_if(
                ctx,
                session,
                ticket,
                reason,
                ReleaseCause::WorkerGone,
                still_orphaned,
            );
        }
        let current = self.desk.detail(ticket)?.ticket;
        if current.status != Status::InProgress
            || current.assignee.as_deref() != Some(session.as_str())
            || current.machine.as_ref() != Some(&ctx.machine)
            || current.tree.as_ref() != Some(&held.tree)
        {
            return Ok(false);
        }
        let Some(saved) = self
            .trees
            .save_for_recovery(&held.tree, ticket, session, &|| {
                Ok(still_orphaned() && self.desk.detail(ticket)?.ticket.version == current.version)
            })?
        else {
            return Ok(false);
        };
        if !still_orphaned() {
            return Ok(false);
        }
        self.desk.release(&ReleaseRequest {
            ticket: ticket.clone(),
            machine: ctx.machine.clone(),
            session: session.clone(),
            note: format!("{reason} Its work is saved as {}.", saved.branch),
            needs: None,
            saved,
            cause: self.release_cause(&held, ReleaseCause::WorkerGone)?,
            recovery: Some(ClaimRecovery {
                tree: held.tree.clone(),
                version: current.version,
            }),
            hold: None,
            restoration_refused: self.close_was_refused(&held),
            incompatible: None,
        })?;
        if let Some(error) = self.free(&held, None) {
            eprintln!(
                "ignite: recovered {ticket}, but {} not reset: {error}",
                held.tree
            );
        }
        Ok(true)
    }

    /// Returns the lease at the hub, then frees the tree. A refusal that proves the hub
    /// has already closed or taken back the ticket also frees the tree.
    pub(super) fn give_back(
        &self,
        held: &Held,
        release: ReleaseRequest,
        caller: Option<u32>,
    ) -> Result<Given> {
        self.check_transfer(held)?;
        let released = self.desk.release(&release);
        let ended = match released {
            Ok(()) => Ended::Taken,
            Err(error) => self.refused_as_not_held(held, &error).ok_or(error)?,
        };
        Ok(Given {
            saved: release.saved,
            reset: self.free(held, caller),
            ended,
        })
    }

    pub(super) fn close(&self, ctx: &Context, req: &Request) -> Reply {
        let CloseArgs {
            reason,
            allow_off,
            discard,
            landed,
            abandon_reverted,
            replaced_by,
        } = match parse_close(req) {
            Ok(parsed) => parsed,
            Err(reply) => return reply,
        };
        let held = match self.held_for(req) {
            Ok(held) => held,
            Err(reply) => return reply,
        };
        if let Err(error) = self.check_transfer(&held) {
            return failure(&error, "The stack remains in your checkout");
        }
        let detail = self.desk.detail(&held.ticket).ok();
        let ticket = detail
            .as_ref()
            .map(|detail| &detail.ticket)
            .or_else(|| held.brief.as_ref().map(|brief| &brief.ticket));
        if !discard {
            match self.refuse_close_work(ctx, &held, ticket, landed) {
                Ok(None) => {}
                Ok(Some(refused)) => return refused,
                Err(error) => return failure(&error, &format!("{} is still open", held.ticket)),
            }
        }
        let reason = match Self::reverted_close(&held, ticket, reason, abandon_reverted.as_deref())
        {
            Ok(reason) => reason,
            Err(refused) => {
                lock(&self.state).close_refused.insert(held.tree.clone());
                return refused;
            }
        };
        if !allow_off {
            let off = off_checks::on_ticket(ctx, &held.ticket);
            if let Some(refused) = off_checks::refusal("close", &held.ticket, &off) {
                return refused;
            }
        }
        let title = brief::title_of(held.brief.as_ref(), &held.ticket);
        let closed = self.desk.close(
            &held.ticket,
            &ctx.machine,
            &held.session,
            &reason,
            allow_off,
            replaced_by.as_ref(),
        );
        let ended = match closed {
            Ok(()) => Ended::Taken,
            Err(error) => match self.refused_as_not_held(&held, &error) {
                Some(ended) => ended,
                None => return failure(&error, &format!("{} is still open", held.ticket)),
            },
        };
        match ended {
            Ended::Taken => {
                let dropped = self.trees.drop_saved(&held.ticket).err();
                let reset = self.free(&held, req.pid);
                brief::closed(&held.ticket, &held.tree, &reason, &title, dropped, reset)
            }
            Ended::AlreadyClosed => {
                let dropped = self.trees.drop_saved(&held.ticket).err();
                let reset = self.free(&held, req.pid);
                if let Some(error) = dropped {
                    eprintln!(
                        "ignite: the saved branch of {} remains: {error}",
                        held.ticket
                    );
                }
                brief::already_closed(&held.ticket, &held.tree, &title, reset)
            }
            // The ticket stays open for whoever works it next, so its work is saved, not
            // dropped.
            Ended::NotHeld => match self.trees.save(&held.tree, &held.ticket) {
                Ok(saved) => {
                    let reset = self.free(&held, req.pid);
                    brief::not_held(&held.ticket, &held.tree, &saved, &title, reset)
                }
                Err(error) => failure(&error, &format!("{} not saved", held.tree)),
            },
        }
    }

    /// Whether [`Claims::reverted_close`] refused a close of the ticket `held` names. The release
    /// that follows says so, and the hub then keeps the ticket from other workers, who would find
    /// the same finished work and the same refusal.
    fn close_was_refused(&self, held: &Held) -> bool {
        lock(&self.state).close_refused.contains(&held.tree)
    }

    /// The close reason for a ticket a tip round reverted, or the refusal of its close. Closing
    /// such a ticket leaves its work reverted on the tip, so it needs `--abandon-reverted
    /// "<why>"`, and the reason recorded on the ticket says so. A landing that does not apply
    /// the work again leaves the ticket open for the same reason (see `routes::dispatch` in the
    /// hub). When the ticket cannot be read, the close goes ahead as it did before this check.
    fn reverted_close(
        held: &Held,
        ticket: Option<&Ticket>,
        reason: String,
        abandon: Option<&str>,
    ) -> std::result::Result<String, Reply> {
        let Some(mark) = ticket.and_then(|ticket| Mark::of(&ticket.metadata)) else {
            return Ok(reason);
        };
        let ticket = &held.ticket;
        match abandon {
            Some(why) => Ok(format!(
                "{reason} (left reverted by {}: {})",
                mark.revert,
                why.trim()
            )),
            None => Err(Reply::text(
                Exit::Conflict,
                format!(
                    "refused  {ticket}'s work is no longer on the tip: {} reverted it. Apply it \
                     again with `{}`, fix the failure and run `ignite land`. If the work is back \
                     in another form or no longer wanted, run `ignite close -m \"<reason>\" \
                     --abandon-reverted \"<why>\"`. If nothing is left to land and you cannot \
                     say so, run `ignite release`: the hub then checks the branches itself \
                     and sends the ticket to no other worker meanwhile.",
                    mark.revert,
                    mark.restore_command()
                ),
            )),
        }
    }

    /// What the hub's refusal of a release or close means, when it only means that the hub no
    /// longer holds the ticket for the session. Any other refusal is `None`, and the session
    /// keeps the ticket.
    pub(super) fn refused_as_not_held(&self, held: &Held, error: &Error) -> Option<Ended> {
        if !matches!(error, Error::Conflict(_)) {
            return None;
        }
        match self.at_hub(&held.ticket, &held.session) {
            AtHub::Closed => Some(Ended::AlreadyClosed),
            AtHub::Lost => Some(Ended::NotHeld),
            AtHub::Held | AtHub::Away | AtHub::Unknown => None,
        }
    }

    /// What the hub says of `ticket`, which this machine holds for `session`.
    pub(super) fn at_hub(&self, ticket: &TicketId, session: &SessionId) -> AtHub {
        match self.desk.detail(ticket) {
            Err(_) => AtHub::Unknown,
            Ok(detail) if detail.ticket.status == Status::Closed => AtHub::Closed,
            Ok(detail) if detail.ticket.assignee.as_deref() == Some(session.as_str()) => {
                AtHub::Held
            }
            Ok(detail) if awaits_return(&detail.ticket, session) => AtHub::Away,
            Ok(_) => AtHub::Lost,
        }
    }

    /// Frees the trees of held tickets that the hub no longer holds for their session: closed
    /// by hand (`ignite ticket close`), or reopened or reassigned at the hub, none of which tells
    /// the daemon. A tree that a previous daemon leased (`at` unknown) is freed only when its
    /// ticket is closed, because it may be a waiting `ignite start`'s tree that the session has
    /// not claimed yet. The tree's work is saved first, like a release; if the save fails the
    /// ticket stays held and the next tick tries again.
    pub(super) fn free_lost_tickets(&self) {
        self.forget_released();
        let held: Vec<Held> = lock(&self.state).held.values().cloned().collect();
        for held in held {
            if held.branch.starts_with("stack:") {
                continue;
            }
            let gone = match self.at_hub(&held.ticket, &held.session) {
                AtHub::Closed => "closed",
                AtHub::Lost if held.at.is_some() => "no longer held",
                AtHub::Lost | AtHub::Held | AtHub::Away | AtHub::Unknown => continue,
            };
            if let Err(error) = self.free_saved(&held) {
                eprintln!("ignite: {} is {gone} but {error}", held.ticket);
            }
        }
    }

    /// Saves the work of `session`'s tree for `ticket` and frees the tree, for a ticket the hub
    /// gave to someone else, closed or saw changed while this machine was away (see
    /// `ignite_core::protocol::returning`). Returns the saved branch, or `None` when the session
    /// holds no tree for the ticket. A failed save keeps the tree, and is the error.
    pub fn free_lost(&self, session: &SessionId, ticket: &TicketId) -> Result<Option<String>> {
        self.forget_released();
        let held = {
            let state = lock(&self.state);
            let found = state
                .held
                .values()
                .find(|h| &h.session == session && &h.ticket == ticket);
            found.cloned()
        };
        let Some(held) = held else {
            return Ok(None);
        };
        self.check_transfer(&held)?;
        let saved = self.trees.save(&held.tree, &held.ticket)?;
        if let Some(error) = self.free(&held, None) {
            eprintln!("ignite: {} not reset: {error}", held.tree);
        }
        Ok(Some(saved.branch))
    }

    /// Saves a tree's work and frees it, for a ticket nobody on this machine holds any more.
    /// A failed save keeps the ticket held.
    pub(super) fn free_saved(&self, held: &Held) -> std::result::Result<(), String> {
        self.check_transfer(held).map_err(|e| e.to_string())?;
        if let Err(error) = self.trees.save(&held.tree, &held.ticket) {
            return Err(format!("{} not saved: {error}", held.tree));
        }
        match self.free(held, None) {
            Some(error) => Err(format!("{} not reset: {error}", held.tree)),
            None => Ok(()),
        }
    }

    /// Forgets a held ticket and resets its tree; returns the reset's failure, if any.
    pub(super) fn free(&self, held: &Held, caller: Option<u32>) -> Option<Error> {
        {
            let mut state = lock(&self.state);
            state.held.remove(&held.tree);
            state.close_refused.remove(&held.tree);
            state.dirty.remove(&held.ticket);
        }
        let _ = shown::clear(&lock(&self.db), held.tree.as_str());
        // A ticket released or closed here lands from no recheck of its last gate's failures
        // (see `crate::land::recheck_first`), and has lost no passes yet (`crate::land::turn`).
        let _ = ignite_store::local::land_refusals::forget(&lock(&self.db), held.ticket.as_str());
        let _ =
            ignite_store::local::land_broken_bases::forget(&lock(&self.db), held.ticket.as_str());
        let _ =
            ignite_store::local::land_lost_passes::forget(&lock(&self.db), held.ticket.as_str());
        self.forget_activity(&held.tree);
        self.reset_tree(&held.tree, caller).err()
    }

    /// Resets and frees a tree. A failure is remembered so that [`Claims::tick`] retries it:
    /// the tree is then leased to a ticket that nothing on this machine holds any more.
    pub(super) fn reset_tree(&self, tree: &TreeId, caller: Option<u32>) -> Result<()> {
        let result = self.trees.reset(tree, caller);
        let mut state = lock(&self.state);
        if result.is_err() {
            state.reset_failed.insert(tree.clone());
        } else {
            state.reset_failed.remove(tree);
        }
        result
    }

    /// Retries the reset of every tree whose reset failed earlier.
    pub(super) fn retry_failed_resets(&self) {
        let failed: Vec<TreeId> = lock(&self.state).reset_failed.iter().cloned().collect();
        for tree in failed {
            let still_held = lock(&self.state).held.contains_key(&tree);
            if still_held {
                lock(&self.state).reset_failed.remove(&tree);
            } else if let Err(error) = self.reset_tree(&tree, None) {
                eprintln!("ignite: tree {tree} is still not reset: {error}");
            }
        }
    }

    /// Drops the held tickets whose tree is no longer leased to the same session. A landing
    /// frees its ticket's tree through the build trees, not through this module, so the entry
    /// would otherwise outlive the lease: it would still answer for the tree's path, and the
    /// stall check would try to release a ticket that is already closed.
    pub(super) fn forget_released(&self) {
        let trees: Vec<(TreeId, SessionId)> = lock(&self.state)
            .held
            .values()
            .map(|h| (h.tree.clone(), h.session.clone()))
            .collect();
        for (tree, session) in trees {
            let row = tree_rows::get(&lock(&self.db), tree.as_str());
            // A row that cannot be read, or that does not exist, proves nothing, so the entry
            // stays.
            let Ok(Some(row)) = row else { continue };
            let leased = row.state == tree_rows::State::Leased.as_str()
                && row.session.as_deref() == Some(session.as_str());
            if leased && let Some(new) = super::held_from_row(&row, self.clock.now()) {
                let mut state = lock(&self.state);
                if let Some(held) = state.held.get_mut(&tree) {
                    renew(held, new);
                }
            }
            if !leased {
                let mut state = lock(&self.state);
                state.close_refused.remove(&tree);
                if let Some(held) = state.held.remove(&tree) {
                    state.dirty.remove(&held.ticket);
                }
                drop(state);
                let _ = shown::clear(&lock(&self.db), tree.as_str());
                self.forget_activity(&tree);
            }
        }
    }
}

/// Follows a lease whose row changed under the same session. A stack moves the lease between
/// its parent and successor and changes its branch, but the lease itself (`at`, `base`, the
/// last activity) stays. Only what belongs to one ticket, its brief and whether its comments
/// were read, is dropped when the ticket changes. Rebuilding the whole entry from the row lost
/// `at`, after which a stack's ticket closed at the hub was never freed.
fn renew(held: &mut Held, new: Held) {
    if held.ticket != new.ticket {
        held.brief = None;
        held.synced = false;
    }
    held.ticket = new.ticket;
    held.branch = new.branch;
}

/// `ignite release`: saves the tree's work, gives the ticket back and frees its tree.
pub struct ReleaseVerb(pub Arc<Claims>);

impl Verb for ReleaseVerb {
    fn name(&self) -> &'static str {
        "release"
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        self.0.release(ctx, req)
    }
}

/// `ignite close`: closes a ticket that needs no landing and frees its tree.
pub struct CloseVerb(pub Arc<Claims>);

impl Verb for CloseVerb {
    fn name(&self) -> &'static str {
        "close"
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        self.0.close(ctx, req)
    }
}

/// Turns the `--needs` value of `ignite release` into what the hub records. A name in
/// `[capabilities]` becomes its `needs:<name>` label, so the ticket is never offered to a
/// machine that lacks the capability. `person`, an operating system and a configured machine's
/// name pass through unchanged. Any other name is refused with the known capabilities, because
/// the hub would otherwise pin the ticket to a machine that does not exist.
fn resolve_needs(
    config: &ignite_core::config::Config,
    needs: Option<String>,
) -> std::result::Result<Option<String>, Reply> {
    let Some(raw) = needs else { return Ok(None) };
    let name = raw.trim();
    if config.capabilities.declares(name) {
        return Ok(Some(ignite_core::needs::Capability::new(name).label()));
    }
    let is_os = serde_json::from_value::<ignite_core::config::Os>(serde_json::Value::String(
        name.to_owned(),
    ))
    .is_ok();
    if name == super::NEEDS_PERSON || is_os || config.machine.contains_key(name) {
        return Ok(Some(raw));
    }
    let known: Vec<&str> = config
        .capabilities
        .names
        .keys()
        .map(String::as_str)
        .collect();
    Err(super::parse::usage(&format!(
        "--needs {name} is not a capability, an operating system or a machine; \
         the capabilities are: {}",
        known.join(", ")
    )))
}
