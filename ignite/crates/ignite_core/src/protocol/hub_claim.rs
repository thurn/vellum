//! One persistent ticket tree can carry a bounded set of companions.
use crate::ids::{CheckName, MachineId, SessionId, TicketId, TreeId};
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

/// The hub keeps the binding even when the original train can no longer accept a fix.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairTarget {
    #[default]
    Ordinary,
    Inactive,
    Active(TrainRepairTarget),
}

impl RepairTarget {
    pub fn ordinary(&self) -> bool {
        matches!(self, Self::Ordinary)
    }
}

/// The active release train that this ticket may repair.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainRepairTarget {
    pub pin: crate::tipround::shared::train::Pin,
    /// The original landing receipt when confirmed attribution covers a current failing input.
    pub source: Option<crate::ids::Commit>,
    pub defer_at: crate::time::Timestamp,
}

/// `GET /regressions/train-gate`: what the landing gate of a ticket that repairs a release train,
/// or adapts such a repair to staging, runs besides the builds and lints of what it edits. The
/// next generation or the next train verifies everything else.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainGate {
    /// The checks the ticket must fix: they failed on the train, or got no verdict there.
    pub failed: Vec<CheckName>,
    /// The displaced catches that the train's next generation forces. Empty for an adaptation,
    /// and past the train's deadline, when a generation defers them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub witnesses: Vec<CheckName>,
    /// The files in which the repair conflicted with staging. Empty for a repair.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<String>,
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
    /// The previous Codex worker's release note, including the work the hub could verify.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_handoff: Option<String>,
    /// The ticket's image attachments, which `ignite start` lists with the command that fetches
    /// each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<crate::protocol::attachments::Attachment>,
    /// Selected verbatim sections of the parent epic, when the child names any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epic_design: Option<crate::protocol::tickets::EpicDesign>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair_target: Option<TrainRepairTarget>,
}

/// A single successor can use the original checkout during a private
/// worker's landing. A retry must use the same lease and frozen parent.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StackAction {
    Begin,
    Ready,
    Pause,
    Inspect,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StackRequest {
    pub machine: MachineId,
    pub session: SessionId,
    pub tree: TreeId,
    pub parent: TicketId,
    pub commit: crate::ids::Commit,
    pub action: StackAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure: Option<crate::dispatch_pressure::DispatchPressure>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StackReply {
    /// The successor; `None` only when `gone` is set.
    #[serde(default)]
    pub child: Option<TicketId>,
    pub paused: bool,
    pub published: Option<crate::ids::Commit>,
    pub discarded_cpu_s: f64,
    pub wait_saved_s: f64,
    /// The hub holds no stack for this parent, worker and commit: the parent was released or
    /// closed at the hub, or it landed after its successor went elsewhere. Only `inspect` and
    /// `pause` answer this; the worker then ends its local stack lease.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
}
