//! The steps of a train's join with `staging`, and when each began.
//!
//! On December 28, 2026 the joins of trains 54 and 56 took 22 minutes each, and the hub had
//! recorded only their start and end. It took a comparison of lease times to find that 20 of
//! those minutes went to a wait for an open ticket and 2 to the gate and the push.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::time::Timestamp;

/// One step of a join. Each lasts until the next one begins or the train completes. A gate that
/// follows [`JoinStep::Lease`] runs while the join holds the `staging` lease.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JoinStep {
    /// The hub does not offer the join: an adaptation ticket was closed, and the history of
    /// `staging` does not show the landing that delivered it. Only the hub records this step.
    Adaptation,
    /// The verifier builds the merge and waits for a build tree to gate it in.
    Tree,
    Gate,
    /// The verifier waits for the `staging` lease.
    Lease,
    Push,
}

impl fmt::Display for JoinStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Adaptation => "waiting for the landing of a closed adaptation ticket",
            Self::Tree => "merging and waiting for a build tree",
            Self::Gate => "running the staging gate",
            Self::Lease => "waiting for the staging lease",
            Self::Push => "pushing to staging",
        })
    }
}

/// One step that the hub recorded, by the hub's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinStepEntry {
    pub step: JoinStep,
    pub at: Timestamp,
    /// When the next step began or the train completed. `None` while the step goes on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
}
