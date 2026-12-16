//! The mark a tip round's revert leaves on the reverted ticket ([`REVERTED_KEY`]), and whether
//! a later landing of that ticket applies the reverted work again.
//!
//! The ticket is reopened with the mark, and the mark is cleared only by a landing that
//! restores the reverted change, or by `ignite close --abandon-reverted`. A landing of only the
//! fix for the failing check once closed a reopened ticket while its feature stayed reverted on
//! the integration branch, and nothing showed it for five days.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::ids::Commit;
use crate::traits::{Git, Result};

pub use super::tickets::REVERTED_KEY as KEY;

/// What [`KEY`] records about the revert.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The commit that undid the landing.
    pub revert: Commit,
    /// The revert undid a range of landings, so the work comes back by picking this ticket's
    /// own `landed` commits, not by reverting the revert.
    pub range: bool,
    /// The ticket's commits that were undone, oldest first.
    pub landed: Vec<Commit>,
    /// The release train kept the change on staging, so it was never removed there.
    pub retained: bool,
}

impl Mark {
    /// The mark in a ticket's metadata, if it has one that names a valid revert commit.
    pub fn of(metadata: &BTreeMap<String, Value>) -> Option<Mark> {
        let value = metadata.get(KEY)?;
        let revert = Commit::new(value.get("revert")?.as_str()?).ok()?;
        let landed = value
            .get("landed")
            .and_then(Value::as_array)
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .filter_map(|sha| Commit::new(sha).ok())
                    .collect()
            })
            .unwrap_or_default();
        Some(Mark {
            revert,
            range: value.get("range").and_then(Value::as_bool) == Some(true),
            landed,
            retained: value.get("retained").and_then(Value::as_bool) == Some(true),
        })
    }

    /// The command that applies the reverted work again on top of the tip.
    pub fn restore_command(&self) -> String {
        if self.range {
            let commits: Vec<String> = self.landed.iter().map(ToString::to_string).collect();
            format!("git cherry-pick -x {}", commits.join(" "))
        } else {
            format!("git revert --no-edit {}", self.revert)
        }
    }

    /// The sentence that opens the brief and the reopening comment of a reverted ticket.
    pub fn opening(&self) -> String {
        let short = self
            .revert
            .as_str()
            .get(..10)
            .unwrap_or(self.revert.as_str());
        format!(
            "This ticket's work is no longer on the tip: {short} reverted it, so your landing \
             must apply it again with `{}` together with the fix.",
            self.restore_command()
        )
    }

    /// Whether `head`, landed from `base`, holds the reverted change. A change the release
    /// train retained on staging was never removed, so any landing holds it.
    pub fn restored_by(&self, git: &dyn Git, base: &Commit, head: &Commit) -> Result<bool> {
        if self.retained {
            return Ok(true);
        }
        let landed: &[Commit] = if self.range { &self.landed } else { &[] };
        git.restores(base, head, &self.revert, landed)
    }
}
