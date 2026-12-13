//! A command and the attribution for its build and disk use.
use super::{
    Class, Commit, CompileUnit, MachineId, Outcome, SessionId, TicketId, Timestamp, TreeId,
};
use serde::{Deserialize, Serialize};

/// The record one command leaves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub machine: MachineId,
    pub ticket: Option<TicketId>,
    pub session: Option<SessionId>,
    pub tree: Option<TreeId>,
    /// The verb, such as `test`, or `build`, `tip` or `idle` for the daemon's own work.
    pub verb: String,
    pub class: Class,
    pub family: Option<String>,
    pub queued_s: f64,
    pub wall_s: f64,
    pub cpu_s: f64,
    pub instructions: Option<f64>,
    pub peak_mb: u64,
    pub outcome: Option<Outcome>,
    pub commit: Option<Commit>,
    /// The Ignite commit that produced the record.
    pub ignite: String,
    pub at: Timestamp,
    /// Output bytes recovered by a tree cleanup, measured in the same units as its ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_freed: Option<u64>,
    /// The same ID follows a ticket's checks and builds through one landing attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// Why the planner requested this build. Other commands and older daemons omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_reason: Option<String>,
    /// The family that requested a product build. The product is still in family.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_for: Option<String>,
    /// Disk observations for a cloud check or landing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk: Option<DiskObservation>,
    /// Per-crate compile costs measured by the compiler wrapper.
    #[serde(default)]
    pub compile_units: Vec<CompileUnit>,
}

/// Disk admission inputs or the lowest free space observed during a verb.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DiskObservation {
    Wait {
        admissions: Vec<DiskAdmission>,
    },
    Refused {
        admission: DiskAdmission,
        /// Logical size of eligible configured outputs still on disk.
        reclaimable_bytes: Option<u64>,
        reclaimed_bytes: u64,
        reason: String,
    },
    /// What a `check` or `land` verb did to its machine's volume, sent as the verb ends. A null
    /// minimum means none of the probes produced a reading. A cloud session also sends the size
    /// of its volume, so the lowest free space gives the most the verb used, and the build packs
    /// it took from the mirror (an empty list when it took none). Both are absent from fleet
    /// machines' records and from cloud records made before they were sent.
    Progress {
        min_free_bytes: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total_bytes: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        packs: Option<Vec<PackTaken>>,
    },
}

/// A build pack a cloud tree downloaded from the mirror and unpacked during a verb.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackTaken {
    /// The commit the pack was built at.
    pub commit: String,
    /// How many first-parent commits the pack's commit is behind the tree's.
    pub behind: u64,
    pub bytes: u64,
}

/// The inputs when a build starts waiting for disk space or is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskAdmission {
    pub at: Timestamp,
    pub product: String,
    pub free_bytes: u64,
    pub predicted_growth_bytes: u64,
    pub reserved_bytes: u64,
    /// Recent measured growth before the margin, or null when the estimate used the fallback.
    pub measured_growth_bytes: Option<u64>,
}
