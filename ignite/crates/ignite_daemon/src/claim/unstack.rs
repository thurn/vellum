//! `ignite release` from a stack whose parent failed its gate (`Phase::Paused`) or is being
//! repaired (`Phase::Repair`). The tree holds two tickets' work on two branches, and the hub
//! holds both tickets for the session, so an ordinary release would save one branch and give
//! back one ticket. Until this existed, every release of such a tree was refused, and the only
//! way out was a successful landing of the parent.

use std::fmt::Write;

use ignite_core::protocol::client::Reply;
use ignite_core::protocol::hub::{ReleaseCause, StackAction, StackRequest};
use ignite_core::traits::Result;

use super::finish::Ended;
use super::parse::failure;
use super::{Claims, Held, ReleaseRequest, Saved, brief, lock};
use crate::server::Context;
use crate::trees::continuation::{self, Phase, Stack};

/// What `ignite release` was asked: its note, `--needs`, cause and hold.
type Asked = (
    String,
    Option<String>,
    ReleaseCause,
    Option<ignite_core::protocol::hub::ReleaseHold>,
);

impl Claims {
    /// The stack in `held`'s tree, when its parent failed its gate or is being repaired.
    pub(super) fn failed_stack(&self, held: &Held) -> Option<Stack> {
        let lease = continuation::load(&lock(&self.db), &held.tree).ok()?;
        lease
            .stack
            .filter(|s| matches!(s.phase, Phase::Paused | Phase::Repair))
            .filter(|s| s.request.session == held.session)
    }

    /// Tells the hub the stack stopped, saves the parent's and the successor's branches to
    /// their saved branches, releases the parent at the hub (which also gives back the
    /// successor) and frees the tree.
    pub(super) fn release_stack(
        &self,
        ctx: &Context,
        held: &Held,
        stack: &Stack,
        asked: Asked,
        caller: Option<u32>,
    ) -> Reply {
        let parent = &stack.request.parent;
        match self.give_back_stack(ctx, held, stack, asked, caller) {
            Ok((saved, child, ended, reset)) => {
                let title = brief::title_of(None, parent);
                let mut reply = match ended {
                    Ended::AlreadyClosed => {
                        brief::already_closed(parent, &held.tree, &title, reset)
                    }
                    Ended::NotHeld => brief::not_held(parent, &held.tree, &saved, &title, reset),
                    Ended::Taken => brief::released(parent, &held.tree, &saved, &title, reset),
                };
                if let Some(child) = child {
                    let _ = write!(
                        reply.text,
                        "\nsuccessor {} saved as {}",
                        stack.child, child.branch
                    );
                }
                reply
            }
            Err(error) => failure(
                &error,
                &format!("{parent} and {} are still yours", stack.child),
            ),
        }
    }

    fn give_back_stack(
        &self,
        ctx: &Context,
        held: &Held,
        stack: &Stack,
        (note, needs, cause, until): Asked,
        caller: Option<u32>,
    ) -> Result<(
        Saved,
        Option<Saved>,
        Ended,
        Option<ignite_core::traits::Error>,
    )> {
        // The release below stops the stack at the hub as well; this only records the pause
        // first, as a failed gate does. A hub that cannot be told now is told by the release.
        let _ = ctx.hub.stack(&StackRequest {
            action: StackAction::Pause,
            ..stack.request.clone()
        });
        let mut saved = self.trees.save_stack(stack)?;
        let mut take = |ticket| {
            let at = saved.iter().position(|(id, _)| id == ticket)?;
            Some(saved.remove(at).1)
        };
        let parent_saved = take(&stack.request.parent).unwrap_or_default();
        let child_saved = take(&stack.child);
        let parent = Held {
            ticket: stack.request.parent.clone(),
            ..held.clone()
        };
        let mut note = super::finish::release_note(&note, &parent_saved);
        if let Some(child) = &child_saved {
            let _ = write!(
                note,
                " Its successor {} is saved as {}.",
                stack.child, child.branch
            );
        }
        let release = ReleaseRequest {
            ticket: parent.ticket.clone(),
            machine: ctx.machine.clone(),
            session: held.session.clone(),
            note,
            needs,
            saved: parent_saved.clone(),
            cause: self.release_cause(&parent, cause)?,
            recovery: None,
            hold: until,
            restoration_refused: false,
            incompatible: None,
        };
        let ended = match self.desk.release(&release) {
            Ok(()) => Ended::Taken,
            Err(error) => self.refused_as_not_held(&parent, &error).ok_or(error)?,
        };
        Ok((parent_saved, child_saved, ended, self.free(held, caller)))
    }
}
