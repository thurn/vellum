//! Check what `ignite close` would discard before giving up the ticket and its tree.

use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::tickets::Ticket;
use ignite_core::traits::{Error, Result};
use serde_json::Value;

use super::{Claims, Held};
use crate::server::Context;

impl Claims {
    pub(super) fn refuse_close_work(
        &self,
        ctx: &Context,
        held: &Held,
        ticket: Option<&Ticket>,
    ) -> Result<Option<Reply>> {
        let files = self.trees.uncommitted(&held.tree)?;
        if !files.is_empty() {
            return Ok(Some(Reply::text(
                Exit::Conflict,
                format!(
                    "refused  {} has uncommitted changes: {}. Commit them and run `ignite land`, \
                     or use `ignite close -m \"<reason>\" --discard` to discard them.",
                    held.tree,
                    files.join(", ")
                ),
            )));
        }

        let mut commits = self.trees.unlanded(&held.tree, &held.branch, None)?;
        if !commits.is_empty()
            && let Some(audit) = ticket.and_then(|ticket| ticket.metadata.get("nightly_audit"))
        {
            let promoted = verified_audit_history(ctx, audit)?;
            commits = self
                .trees
                .unlanded(&held.tree, &held.branch, Some(&promoted))?;
        }
        if commits.is_empty() {
            return Ok(None);
        }

        let ticket = &held.ticket;
        Ok(Some(Reply::text(
            Exit::Conflict,
            format!(
                "refused  {} holds {} unlanded commit(s): {}. Closing {ticket} would delete \
                 them. If they fix {ticket}, run `ignite land`; if they are not needed, run \
                 `ignite close -m \"<reason>\" --discard`.",
                held.tree,
                commits.len(),
                commits.join("; ")
            ),
        )))
    }
}

/// A nightly batch can advance beyond the audit's recorded baseline after a promotion. Fetch
/// the verified branch because a worker can fetch each batch by commit without updating its refs.
fn verified_audit_history(ctx: &Context, audit: &Value) -> Result<Commit> {
    let baseline: Commit = audit["commit"]
        .as_str()
        .and_then(|sha| sha.parse().ok())
        .ok_or_else(|| Error::Conflict("the nightly audit has no recorded baseline".to_owned()))?;
    let promoted = ctx.git.tip(&ctx.config.repository.master)?;
    if !ctx.git.is_ancestor(&baseline, &promoted)? {
        return Err(Error::Conflict(format!(
            "nightly audit baseline {baseline} could not be verified in promoted history"
        )));
    }
    Ok(promoted)
}
