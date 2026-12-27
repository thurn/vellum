//! How a landing ends once its push has succeeded: the hub is told, and the ticket's tree is freed.

use ignite_core::ids::Commit;
use ignite_core::protocol::client::Request;
use ignite_core::traits::Error;

use super::env::TicketTree;
use super::records::LandingRecord;
use super::replies::Settled;
use super::{Landing, line, recovery};
use crate::server::Context;

impl Landing {
    /// [`Landing::settle`], with the ticket tree released parked at `park_at`.
    pub(super) fn settle_parked(
        &self,
        ctx: &Context,
        req: &Request,
        held: &TicketTree,
        record: &LandingRecord,
        park_at: &Commit,
    ) -> Settled {
        self.forget_refusal(&held.ticket);
        self.records.forget_progress(&held.ticket);
        if ctx.hub.is_distant() {
            crate::steps::waited::send_before_landing();
        }
        let closed =
            match self
                .records
                .deliver(ctx.hub.as_ref(), record, self.trees.dispatch_pressure())
            {
                Ok(_) => recovery::unrestored_note(ctx, &record.landed)
                    .unwrap_or_else(|| "ticket closed".to_owned()),
                Err(Error::Unreachable(_)) => "the ticket closes when the hub returns".to_owned(),
                Err(error) => format!("the hub refused the record ({error}); it is kept"),
            };
        self.free_after_push(ctx, req, held, park_at, closed)
    }

    pub(super) fn free_after_push(
        &self,
        ctx: &Context,
        req: &Request,
        held: &TicketTree,
        park_at: &Commit,
        closed: String,
    ) -> Settled {
        let ticket = &held.ticket;
        if ctx.tree.as_ref() != Some(&held.tree) {
            return Settled {
                closed,
                released: "The session keeps its successor checkout".to_owned(),
                problems: Vec::new(),
            };
        }
        let mut problems = Vec::new();
        let released = match self.trees.release_ticket(&held.tree, park_at, req.pid) {
            Ok(()) => format!("{} released", held.tree),
            Err(error) => {
                problems.push(line(
                    "warning",
                    format!("{} not released: {error}", held.tree),
                ));
                format!("{} still leased", held.tree)
            }
        };
        if let Err(error) = self.trees.delete_saved(ticket) {
            problems.push(line(
                "warning",
                format!("the saved branch of {ticket} was not deleted: {error}"),
            ));
        }
        Settled {
            closed,
            released,
            problems,
        }
    }
}
