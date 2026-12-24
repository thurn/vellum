//! `ignite release` in a cloud session. The hub claims a cloud ticket for its session at the
//! launch, before there is a tree. A session whose `ignite start` failed before it leased one
//! holds the ticket only at the hub, so [`ReleaseVerb`], which needs the tree's lease, could not
//! give it back, and the session held the ticket for hours.

use std::sync::{Arc, OnceLock, Weak};

use ignite_core::ids::{SessionId, TicketId};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::traits::Result;

use crate::claim::{Claims, ReleaseVerb};
use crate::cloud_hub::CloudHub;
use crate::server::{Context, Server, Verb};
use crate::trees::{Kind, Trees};

/// What the container's session holds, in its tree and at the hub.
pub struct CloudHolding {
    /// The container's own session, from its session file.
    pub session: SessionId,
    pub trees: Trees,
    pub hub: Arc<CloudHub>,
}

impl CloudHolding {
    /// The ticket the session holds a tree for.
    pub fn in_tree(&self) -> Result<Option<TicketId>> {
        Ok(self
            .trees
            .status()?
            .trees
            .into_iter()
            .filter(|tree| tree.kind == Kind::Ticket && tree.state == "leased")
            .find(|tree| tree.session.as_deref() == Some(self.session.as_str()))
            .and_then(|tree| TicketId::new(tree.ticket?).ok()))
    }

    /// The session's ticket when it holds no tree but the hub still has the ticket in
    /// progress for it.
    pub fn unleased(&self) -> Result<Option<TicketId>> {
        if self.in_tree()?.is_some() || !self.hub.holds_own_ticket()? {
            return Ok(None);
        }
        Ok(Some(self.hub.ticket_id().clone()))
    }
}

/// [`ReleaseVerb`], which also gives back a ticket that no tree holds.
pub struct CloudReleaseVerb {
    pub inner: ReleaseVerb,
    pub claims: Arc<Claims>,
    pub holding: Arc<CloudHolding>,
    /// Set once the server exists, to check the tree's lease.
    pub server: Arc<OnceLock<Weak<Server>>>,
}

impl Verb for CloudReleaseVerb {
    fn name(&self) -> &'static str {
        "release"
    }

    /// The verb checks the lease itself, once it knows that a tree holds the ticket.
    fn needs_the_tree_lease(&self) -> bool {
        false
    }

    fn waits_for_a_held_tree(&self) -> bool {
        self.inner.waits_for_a_held_tree()
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let session = &self.holding.session;
        if req.session.as_ref() == Some(session) {
            match self.holding.unleased() {
                Ok(Some(ticket)) => {
                    return self
                        .claims
                        .release_unleased_command(ctx, req, session, &ticket);
                }
                Ok(None) => {}
                // A hub that cannot be asked leaves the answer to the tree's lease below.
                Err(error) => eprintln!("ignite: cannot read the session's ticket: {error}"),
            }
        }
        let server = self.server.get().and_then(Weak::upgrade);
        let Some(server) = server else {
            return Reply::text(Exit::Usage, "failed   the daemon is stopping");
        };
        match server.refuse_without_lease(ctx) {
            Some(refusal) => refusal,
            None => self.inner.run(ctx, req),
        }
    }
}
