//! Check what `ignite close` would discard before giving up the ticket and its tree.

use std::collections::BTreeSet;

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
        landed: bool,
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

        let compared = ctx.git.tip(&ctx.config.repository.staging).and_then(|tip| {
            let unique = self.trees.unique_work(&held.tree, &held.branch, &tip)?;
            Ok((tip, unique))
        });
        let ticket = &held.ticket;
        let held_commits = format!(
            "refused  {} holds {} unlanded commit(s): {}.",
            held.tree,
            commits.len(),
            commits.join("; ")
        );
        let staging = &ctx.config.repository.staging;
        let comparison = match compared {
            Ok((tip, unique)) if unique.is_none() => {
                if landed {
                    return Ok(None);
                }
                return Ok(Some(Reply::text(
                    Exit::Conflict,
                    format!(
                        "{held_commits} Their work is already on `{staging}`: merging them into \
                         its tip {tip} changes no file (`git diff {tip}...HEAD` shows what they \
                         changed). There is nothing to land. Finish with `ignite close -m \
                         \"<reason>\" --landed`, which compares again and then deletes them."
                    ),
                )));
            }
            Ok((tip, unique)) => format!(
                "Compared with `{staging}` at {tip}, they hold work it lacks.{}{} See it with \
                 `git diff {tip}...HEAD`.",
                listed(" Merging them would change", &unique.changed),
                listed(
                    " They conflict with it, so equivalence cannot be verified, in",
                    &unique.conflicts
                ),
            ),
            Err(error) if landed => return Err(error),
            Err(error) => format!("They could not be compared with `{staging}`: {error}."),
        };
        Ok(Some(Reply::text(
            Exit::Conflict,
            format!(
                "{held_commits} Closing {ticket} would delete them. {comparison} If they fix \
                 {ticket}, run `ignite land`; if they are not needed, run `ignite close -m \
                 \"<reason>\" --discard`."
            ),
        )))
    }
}

/// `<lead>: a, b.`, or nothing for no files.
fn listed(lead: &str, files: &BTreeSet<String>) -> String {
    if files.is_empty() {
        return String::new();
    }
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    format!("{lead}: {}.", files.join(", "))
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
