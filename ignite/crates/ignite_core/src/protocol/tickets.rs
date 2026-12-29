//! JSON for tickets, the graph, batches, leases, exports and imports.
//! Clients long poll `GET /feed?since=<seq>&wait=<seconds>` for changes.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

pub use super::hub::RepairTarget;
pub use super::leases::{Lease, LeaseBusy, LeaseOp, LeaseReply, LeaseWaiter};
use crate::config::Os;
use crate::ids::{Commit, MachineId, Seq, SessionId, TicketId, TreeId};
use crate::time::Timestamp;

/// The label that marks an automatic escalation to a justiciar.
pub const JUSTICIAR_LABEL: &str = "justiciar";

/// The label for an operator-appointed incident commander.
pub const INCIDENT_LABEL: &str = "incident";

/// The label of a ticket that repairs a failure of a release train.
pub const TRAIN_REPAIR_LABEL: &str = "train-repair";

/// The label of a ticket that adapts a release train's repair to `staging`. While it is open, no
/// train reaches `master`: its own train's join waits for it at first, and then the next train
/// cannot be promoted without it.
pub const TRAIN_ADAPTATION_LABEL: &str = "train-adaptation";

/// When no child can start, the hub files a ticket with this label and the justiciar guide.
pub const GRAPH_REPAIR_LABEL: &str = "graph-repair";

/// The label on the vizier's meta-ticket and on each round copied from it.
pub const VIZIER_LABEL: &str = "vizier";

/// The label on the repository-wide maintenance playbook and each round of it.
pub const MAINTENANCE_LABEL: &str = "maintenance";

/// A ticket's type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TicketType {
    #[default]
    Task,
    Epic,
    Bug,
    Feature,
    Chore,
    Decision,
    Spike,
    Story,
    Milestone,
    /// A scheduled ticket: a template that the hub copies into a new child ticket every
    /// `every_hours` hours ([`crate::schedule`]). Its root ID starts with `M`, and it is never
    /// ready or offered to a worker itself.
    Meta,
}

impl TicketType {
    /// Whether an allocation sets a pool's worker share.
    pub fn has_worker_share(self) -> bool {
        matches!(self, Self::Epic | Self::Milestone | Self::Meta)
    }
}

/// A ticket's status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Open,
    InProgress,
    Blocked,
    Deferred,
    Closed,
    /// Filed but not yet released for implementation, so the pool is never offered it. The hub
    /// files an epic, and a ticket under a pending ticket, this way when the create names no
    /// status; any other ticket is filed `open`. A person releases it with
    /// `ignite ticket update <id> --release`, which makes it and its pending descendants `open`.
    /// A session may still start it by name.
    PendingApproval,
}

/// The regression ticket's confirmed culprit, stored as a ticket ID.
pub const CAUSED_BY_KEY: &str = "caused_by";
/// The original landing's machine and provider, recorded on the ticket when it lands.
pub const CLI_LANDING_KEY: &str = "cli_landing";
/// Temporary routing for a regression or a reopened landing.
pub const CULPRIT_AFFINITY_KEY: &str = "culprit_affinity";
/// The result of the latest attempt to continue the culprit's transcript.
pub const CULPRIT_HANDOFF_KEY: &str = "culprit_handoff";
/// The revert that reopened a ticket.
pub const REVERTED_KEY: &str = "reverted";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliLanding {
    pub machine: MachineId,
    pub provider: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CulpritAffinity {
    pub landing: CliLanding,
    pub machine_label: String,
    /// True when Ignite added this label and may remove it when the repair lands.
    pub added_label: bool,
}

/// Reads a confirmed culprit, including tickets filed before attribution had a metadata key.
pub fn regression_culprit(ticket: &Ticket) -> Option<TicketId> {
    let id = match ticket.metadata.get(CAUSED_BY_KEY) {
        Some(value) => value.as_str()?,
        None => ticket
            .body
            .lines()
            .find_map(|line| line.strip_prefix("caused-by "))?
            .split_whitespace()
            .next()?,
    };
    TicketId::new(id).ok()
}

/// The provider encoded in a worker session ID, `cli-<provider>-<8 hex>`.
pub fn cli_provider(session: &SessionId) -> Option<&str> {
    let (provider, suffix) = session.as_str().strip_prefix("cli-")?.rsplit_once('-')?;
    (!provider.is_empty() && suffix.len() == 8 && suffix.bytes().all(|b| b.is_ascii_hexdigit()))
        .then_some(provider)
}

/// What one ticket landed, which the next ticket's `ignite start` prints.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandedWork {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bundle: Vec<crate::dispatch::SliceMember>,
    pub commits: Vec<Commit>,
    pub files: Vec<String>,
    pub note: String,
    /// The base commit the landing's gate passed on, recorded when the landing replayed its
    /// change onto a newer tip and pushed it without running the gate again (landing by
    /// verdict). The commits between this base and the pushed commit's parent are the ones the
    /// gate never saw beside the change. `None` when the gate ran on the pushed commit's parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gated_base: Option<Commit>,
    /// Exact passes the landing gate saw for checks held by its regression ticket.
    /// A verdict used for replay can come from the gate before the replay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repair_passes: Vec<super::hub::ResultKey>,
    /// Exact passes, on the pushed commit, of the switched-off checks the ticket holds, from a
    /// landing whose gate ran on another base (`gated_base`). Only these switch a check on after
    /// a replay, because `repair_passes` then describes the inputs before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replay_passes: Vec<super::hub::ResultKey>,
    /// Recent product witnesses left to the next candidate by this landing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub displaced_catches: Vec<crate::ids::CheckName>,
    /// What the landing's emergency check heard just before the push. `None` from a landing
    /// made before landings recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emergency_heard: Option<super::emergency::EmergencyHeard>,
}

/// An improvement ticket's estimated saving.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saving {
    /// The rule that filed the ticket, or [`Saving::ESTIMATE`].
    pub rule: String,
    pub subject: String,
    /// `dollars`, `agent-hours` or `core-hours`, per week.
    pub unit: String,
    pub amount: f64,
}

impl Saving {
    /// The `rule` of a saving that a session estimated when it filed the ticket, as a patrol's
    /// round does. No rule of the hub's found it, so none can measure it again after it lands.
    pub const ESTIMATE: &'static str = "estimate";
}

/// The fields a client may set, on create or update. Every field is optional on update.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TicketFields {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub parent: Option<Option<TicketId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acceptance: Option<String>,
    /// Identifies one planned change, even when several tickets deliver it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_id: Option<String>,
    /// The weight assigned before dispatch, independent of later edits to the estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen_weight: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub ticket_type: Option<TicketType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<u8>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub assignee: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub defer_until: Option<Option<Timestamp>>,
    /// Agent minutes to do this ticket's own work. Null clears the estimate.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub estimate_minutes: Option<Option<u32>>,
    /// Agent minutes reserved for work that has yet to be filed. Null clears the reserve.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub unfiled_minutes: Option<Option<u32>>,
    /// The local allocation. Null inherits the parent or pool default.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub allocation: Option<Option<u32>>,
    /// Makes `allocation` temporary: an RFC 3339 time, or a ticket whose claim or close ends it
    /// ([`crate::allocation`]). Only an update takes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocation_until: Option<String>,
    /// The legacy name for a container's allocation.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub workers: Option<Option<u32>>,
    /// A hard cap on the epic's workers.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_workers: Option<Option<u32>>,
    /// A planner's figure for the cores the ticket will use.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub cores: Option<Option<f64>>,
    /// The operating system required for dispatch. Null clears the requirement.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub needs_os: Option<Option<Os>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<bool>,
    /// A meta-ticket's schedule: a copy is due every this many hours.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub every_hours: Option<Option<u32>>,
    /// What the ticket is estimated to save a week. A ticket with a saving is an improvement,
    /// which takes the improvement share of hand-offs. The hub writes the saving of a ticket
    /// that one of its rules files; a client sets one only as an estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saving: Option<Saving>,
}

/// Reads a field that is present, so that `null` means "clear it" and absence (through
/// `#[serde(default)]`) means "leave it". The ticket service's update has exactly these three
/// cases, so the nested option is the wire format, not an accident.
#[allow(clippy::option_option)]
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Reads a field that must be present but may be `null`.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(deserializer)
}

/// A ticket as the hub stores it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: TicketId,
    pub parent: Option<TicketId>,
    pub next_child: u32,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub acceptance: String,
    /// Identifies one planned change, even when several tickets deliver it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_id: Option<String>,
    /// The weight assigned before dispatch, independent of later edits to the estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen_weight: Option<u32>,
    #[serde(default)]
    pub design: String,
    #[serde(default)]
    pub notes: String,
    #[serde(rename = "type")]
    pub ticket_type: TicketType,
    pub status: Status,
    pub priority: u8,
    pub assignee: Option<String>,
    #[serde(default)]
    pub last: u8,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub metadata: BTreeMap<String, serde_json::Value>,
    pub defer_until: Option<Timestamp>,
    pub close_reason: Option<String>,
    pub created_at: Timestamp,
    pub created_by: String,
    pub updated_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    /// The feed position of the last change.
    pub version: Seq,
    #[serde(default)]
    pub workers: Option<u32>,
    #[serde(default)]
    pub allocation: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unfiled_minutes: Option<u32>,
    #[serde(default)]
    pub max_workers: Option<u32>,
    #[serde(default)]
    pub cores: Option<f64>,
    #[serde(default)]
    pub machine: Option<MachineId>,
    #[serde(default)]
    pub session: Option<SessionId>,
    #[serde(default)]
    pub tree: Option<TreeId>,
    #[serde(default)]
    pub claimed_at: Option<Timestamp>,
    #[serde(default)]
    pub landed_at: Option<Timestamp>,
    #[serde(default)]
    pub landed: Option<LandedWork>,
    #[serde(default)]
    pub saving: Option<Saving>,
    /// The operating system the work must happen on.
    #[serde(default)]
    pub needs_os: Option<Os>,
    /// Whether a ticket holding `master` back can go elsewhere when its pinned machine goes silent.
    #[serde(default, deserialize_with = "flag")]
    pub fallback: bool,
    /// A meta-ticket's schedule: a copy is due every this many hours ([`crate::schedule`]).
    #[serde(default)]
    pub every_hours: Option<u32>,
}

impl Ticket {
    /// The local weight, including the legacy field for tickets exported by an older hub.
    pub fn local_allocation(&self) -> Option<u32> {
        self.allocation.or_else(|| {
            if self.ticket_type.has_worker_share() {
                self.workers
            } else {
                crate::shares::legacy_priority(self.priority)
            }
        })
    }
}

/// Reads a flag stored as `true`/`false` or as the integer 0 or 1, as SQLite stores it.
fn flag<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Bool(flag) => Ok(flag),
        serde_json::Value::Number(n) => Ok(n.as_i64().is_some_and(|n| n != 0)),
        serde_json::Value::Null => Ok(false),
        other => Err(serde::de::Error::custom(format!("not a flag: {other}"))),
    }
}

/// A dependency edge's kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeKind {
    #[default]
    Blocks,
    ConditionalBlocks,
    WaitsFor,
    Related,
    DiscoveredFrom,
}

impl EdgeKind {
    /// Whether this kind of edge can keep a ticket from being ready.
    pub const fn blocks(self) -> bool {
        matches!(
            self,
            Self::Blocks | Self::ConditionalBlocks | Self::WaitsFor
        )
    }
}

/// `src` depends on `dst`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Edge {
    pub src: TicketId,
    pub dst: TicketId,
    #[serde(default)]
    pub kind: EdgeKind,
    /// The user approved this blocking edge although `dst` is outside `src`'s outermost epic.
    /// The hub otherwise refuses such an edge, because the epic's worker allocation does not
    /// reach the prerequisite and the epic can stall on it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub external: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    pub ticket: TicketId,
    pub n: u32,
    pub author: String,
    pub at: Timestamp,
    pub text: String,
    #[serde(default)]
    pub legacy_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct History {
    pub ticket: TicketId,
    pub seq: Seq,
    pub actor: String,
    pub at: Timestamp,
    /// `{field: [old, new], ...}`, or an imported event array.
    pub change: serde_json::Value,
}

/// Why a ticket is not ready, by the readiness rule that holds it: 1 the ticket itself is not
/// open or is deferred, 2 its own dependency, 3 an ancestor's dependency, 4 a sibling that must
/// finish before a `last` ticket, 5 a live child. See `crate::ready`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocker {
    pub id: TicketId,
    pub rule: u8,
}

/// The parts of a parent epic's design that a child explicitly asks to see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpicDesign {
    pub epic: TicketId,
    pub text: String,
    /// Section IDs with no unique heading in the design.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<String>,
}

/// The current holder's worker state as reported to the hub.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketWorker {
    pub machine: String,
    pub state: String,
    pub command: Option<String>,
    pub command_since: Option<String>,
    pub command_running: bool,
    pub last_running_at: Option<String>,
}

/// `GET /tickets/<id>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TicketDetail {
    #[serde(default, skip_serializing_if = "RepairTarget::ordinary")]
    pub repair_target: RepairTarget,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warm_products: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<TicketWorker>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bundle: Vec<crate::dispatch::SliceMember>,
    #[serde(flatten)]
    pub ticket: Ticket,
    /// Edges in both directions.
    pub edges: Vec<Edge>,
    pub children: Vec<TicketId>,
    pub ready: bool,
    pub blocked_by: Vec<Blocker>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comments: Option<Vec<Comment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<History>>,
    /// The ticket's earlier IDs and names from earlier trackers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// The `tier:` and `effort:` labels the ticket runs with: each its own, or else its nearest
    /// ancestor's. A worker chooses its model and effort from these, not from `labels`.
    #[serde(default, skip_serializing_if = "crate::pins::ModelLabels::is_empty")]
    pub model_labels: crate::pins::ModelLabels,
}

/// The query of `GET /tickets`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketQuery {
    pub status: Option<Status>,
    #[serde(rename = "type")]
    pub ticket_type: Option<TicketType>,
    pub parent: Option<TicketId>,
    pub ancestor: Option<TicketId>,
    #[serde(default)]
    pub label: Vec<String>,
    #[serde(default)]
    pub label_any: Vec<String>,
    pub search: Option<String>,
    pub assignee: Option<String>,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub all: bool,
    pub limit: Option<u32>,
}

/// A ticket in `GET /graph`, without its long text fields.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphTicket {
    #[serde(flatten)]
    pub ticket: Ticket,
    pub ready: bool,
    pub blocked_by: Vec<Blocker>,
}

/// `GET /graph`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    pub tickets: Vec<GraphTicket>,
    pub edges: Vec<Edge>,
    pub seq: Seq,
}

/// A condition every operation of a batch depends on. Each is an object of exactly the keys
/// shown, as in the ticket service.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Precondition {
    Version {
        id: TicketId,
        version: Seq,
    },
    Assignee {
        id: TicketId,
        #[serde(deserialize_with = "nullable")]
        assignee: Option<String>,
    },
    Status {
        id: TicketId,
        status: Status,
    },
    Seq {
        seq: Seq,
    },
}

/// A dependency named on create: the ticket the new one depends on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dependency {
    /// A ticket ID, or `$<index>` for a ticket created earlier in the same batch.
    pub on: String,
    #[serde(default)]
    pub kind: Option<EdgeKind>,
}

/// Optional boolean on a cloud create operation. The token's own held review waits on
/// the new ticket.
pub const BLOCK_HELD_REVIEW: &str = "block_held_review";

/// One operation of a batch. `id` may be `$<index>`, a ticket created earlier in the batch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    Create {
        fields: TicketFields,
        #[serde(default)]
        parent: Option<String>,
        #[serde(default)]
        deps: Vec<Dependency>,
        #[serde(default)]
        request_key: Option<String>,
    },
    Update {
        id: String,
        #[serde(default)]
        set: Option<TicketFields>,
        #[serde(default)]
        add_labels: Vec<String>,
        #[serde(default)]
        remove_labels: Vec<String>,
        #[serde(default)]
        set_meta: BTreeMap<String, serde_json::Value>,
        #[serde(default)]
        unset_meta: Vec<String>,
    },
    Claim {
        id: String,
    },
    Close {
        id: String,
        reason: String,
        #[serde(default)]
        include_ready: bool,
    },
    Reopen {
        id: String,
    },
    Defer {
        id: String,
        until: Timestamp,
    },
    Comment {
        id: String,
        text: String,
    },
    DepAdd {
        id: String,
        on: String,
        #[serde(default)]
        kind: Option<EdgeKind>,
        /// Allow `on` to lie outside `id`'s outermost epic. Only with the user's approval.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        external: bool,
    },
    DepRemove {
        id: String,
        on: String,
        #[serde(default)]
        kind: Option<EdgeKind>,
    },
}

/// How a `request_key` begins when `ignite ticket batch` derived it from the writing session,
/// the file's operations and the create's position. Since a batch is applied whole, a batch
/// whose creates all have such keys, all already answered, was applied before.
pub const BATCH_KEY_PREFIX: &str = "batch:";

/// The key of `POST /batch`'s reply that lists the tickets the batch's creates made when it was
/// applied before. It is present only when the hub changed nothing for that reason.
pub const EXISTING_TICKETS: &str = "existing";

/// `POST /batch`: every operation succeeds or none does.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BatchRequest {
    #[serde(rename = "if", default)]
    pub preconditions: Vec<Precondition>,
    pub ops: Vec<Operation>,
}

/// One operation's result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationResult {
    pub id: TicketId,
    /// Ancestors closed automatically by a close.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed: Vec<TicketId>,
    /// Tickets a close filed: the child that verifies an epic's acceptance, filed in place of
    /// closing the epic.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filed: Vec<TicketId>,
    /// Ready tickets, for a close with `include_ready`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<Vec<TicketId>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchReply {
    pub seq: Seq,
    pub results: Vec<OperationResult>,
}

/// A 409 from `POST /batch`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchConflict {
    /// The zero-based index of the precondition or operation that failed.
    pub failed: usize,
    pub current: Option<Ticket>,
}

/// One change in the feed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedChange {
    pub seq: Seq,
    /// `ticket`, `lease`, `machine`, `result` or another table's name.
    pub kind: String,
    #[serde(default)]
    pub ticket: Option<TicketId>,
    #[serde(default)]
    pub name: Option<String>,
}

/// `GET /feed?since=<seq>&wait=<seconds>`: empty when the wait ended with nothing new.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedBatch {
    /// The newest position the hub knows.
    pub seq: Seq,
    pub changes: Vec<FeedChange>,
}

/// `GET /snapshots/newest`: when the hub took its newest completed snapshot of its database.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewestSnapshot {
    /// `None` when the hub has no snapshot.
    pub at: Option<Timestamp>,
}

/// A ticket with everything attached, as `GET /export` writes and `POST /import` reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WholeTicket {
    #[serde(flatten)]
    pub ticket: Ticket,
    /// Outgoing edges.
    #[serde(default)]
    pub edges: Vec<Edge>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    #[serde(default)]
    pub history: Vec<History>,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// The ticket's image attachments, without their bytes, which only the hub keeps. An import
    /// leaves the hub's attachment rows as they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<crate::protocol::attachments::Attachment>,
}

/// `POST /import`: up to 200 tickets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportRequest {
    pub tickets: Vec<WholeTicket>,
    /// Replace each stored ticket even when it was updated later than the imported copy, as a
    /// rollback to an earlier moment must. Without it, such a ticket is skipped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub force: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReply {
    pub seq: Seq,
    pub imported: u32,
}

#[cfg(test)]
#[path = "tickets_tests.rs"]
mod tests;
