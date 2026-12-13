//! One persistent ticket tree can carry a bounded set of companions.
use crate::ids::{MachineId, SessionId, TicketId, TreeId};
use crate::protocol::tickets::{LandedWork, Ticket};
use serde::{Deserialize, Serialize};
/// `POST /claims`: `ignite start` turning a reservation (or nothing) into a claim.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub ticket: TicketId,
    pub machine: MachineId,
    pub session: SessionId,
    pub tree: TreeId,
    /// The reservation's code. A reserved ticket is claimed only with it, by any session of the
    /// machine it was reserved for; a claim with a code but no live reservation is refused.
    #[serde(default)]
    pub code: Option<String>,
}

/// What a dependency left behind, printed by `ignite start`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyNote {
    pub ticket: TicketId,
    pub title: String,
    pub landed: Option<LandedWork>,
    pub close_reason: Option<String>,
}

/// The reply to a claim.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TicketBrief {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub companions: Vec<TicketBrief>,
    pub ticket: Ticket,
    pub needs: Vec<DependencyNote>,
    /// The branch on the remote where an earlier release saved the ticket's unfinished work.
    #[serde(default)]
    pub saved_branch: Option<String>,
    /// The ticket's image attachments, which `ignite start` lists with the command that fetches
    /// each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<crate::protocol::attachments::Attachment>,
    /// Selected verbatim sections of the parent epic, when the child names any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epic_design: Option<crate::protocol::tickets::EpicDesign>,
}
