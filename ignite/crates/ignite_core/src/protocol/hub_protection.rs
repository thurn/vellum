//! `POST /landing-protection`: the landings that rebase conflicts ended, and the landings that the
//! hub protects from more of them.
//!
//! On December 24, 2026, 23 of 102 landings on two machines ended in a rebase conflict, and one
//! ticket lost nine landings this way. So the landing of a ticket that lost [`LOST_LANDINGS`]
//! landings to conflicts is protected: any other landing whose commit conflicts with it waits
//! before its push until the protected one ends.

use serde::{Deserialize, Serialize};

use crate::ids::{Commit, TicketId};
use crate::time::Timestamp;

/// How many landings a ticket loses to rebase conflicts before its next one is protected.
pub const LOST_LANDINGS: u32 = 2;

/// How long after a ticket's last conflict its lost landings count, in seconds.
pub const LOST_KEPT_S: f64 = 6.0 * 60.0 * 60.0;

/// How long the landings of one ticket are protected in all, in seconds, until it lands or loses
/// [`LOST_LANDINGS`] more of them. A landing also waits no longer than this in all for the
/// protected landings it conflicts with.
///
/// It was once 45 minutes for each landing. On December 25, 2026 a ticket whose landing failed and
/// began again got another 45 minutes each time, and a landing that conflicted with it waited
/// for 2 hours, until its command ended.
pub const PROTECTED_S: f64 = 30.0 * 60.0;

/// How long the hub believes in a protected landing that has stopped renewing its request, in
/// seconds. Its machine may be gone.
pub const PROTECTION_TTL_S: f64 = 180.0;

/// How many landings are protected at once. In the 24 hours to 6:35 AM Pacific on December 25,
/// 2026, the landings of tickets that had lost [`LOST_LANDINGS`] ran for 93 hours in all, so about
/// four of them at any time.
pub const PROTECTED_AT_ONCE: usize = 4;

/// The ref on the remote that holds the commit of `ticket`'s protected landing.
#[must_use]
pub fn protected_ref(ticket: &TicketId) -> String {
    format!("refs/ignite/protected/{ticket}")
}

/// One request about the landing of `ticket`. A cloud session's ticket is its token's, whatever
/// the request says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectionRequest {
    pub ticket: TicketId,
    pub step: ProtectionStep,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum ProtectionStep {
    /// A landing of the ticket ended in a rebase conflict.
    Lost,
    /// Asks how many landings the ticket has lost.
    Count,
    /// Asks to protect `commit`, or renews that. `landing` is when the landing began, which
    /// tells it from the ticket's other landings. Refused for a ticket that lost too few
    /// landings. [`PROTECTED_AT_ONCE`] landings are protected at once, those that asked first.
    Protect { landing: Timestamp, commit: Commit },
    /// The landing that began at `landing` has ended.
    End { landing: Timestamp },
    /// Asks which protected landings the ticket's landing must not conflict with. The reply names
    /// none to a landing that never waits, and only those that asked earlier to a landing that is
    /// protected itself, so that no two landings wait for each other.
    Look,
}

/// A landing that the hub protects now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectedLanding {
    pub ticket: TicketId,
    pub commit: Commit,
}

/// The answer to a [`ProtectionRequest`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectionReply {
    /// The landings the ticket has lost to conflicts.
    #[serde(default)]
    pub lost: u32,
    /// For [`ProtectionStep::Look`], the landings to wait for if the caller conflicts with them,
    /// the one that asked first at the front.
    #[serde(default)]
    pub all: Vec<ProtectedLanding>,
    /// The first of `all`, for a landing by a build of Ignite that knows only one.
    #[serde(default)]
    pub protected: Option<ProtectedLanding>,
}
