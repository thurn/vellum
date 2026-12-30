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
    /// The commit the tree's branch is based on, for a record that has a `commit`: its merge
    /// base with the integration branch. A build whose base differs from the tree's previous
    /// build of the same product follows a base move (`ignite sync` or `ignite start`), not the
    /// agent's own edit. Older daemons and other commands omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Commit>,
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
    /// Disk observations for a cloud start, check or landing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk: Option<DiskObservation>,
    /// The longest blockers for a `wait` record with cause `cores` or `other`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<String>,
    /// What refused a landing, on the [`LAND_REFUSAL`] record of one that ended without landing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<LandRefusal>,
    /// Per-crate compile costs measured by the compiler wrapper.
    #[serde(default)]
    pub compile_units: Vec<CompileUnit>,
}

impl Record {
    /// Wait and disk measurements share the verb's attribution but carry no command cost.
    pub fn timing(machine: MachineId, class: Class, at: Timestamp, ignite: String) -> Self {
        Self {
            machine,
            class,
            at,
            ignite,
            ticket: None,
            session: None,
            tree: None,
            verb: "wait".to_owned(),
            family: None,
            queued_s: 0.0,
            wall_s: 0.0,
            cpu_s: 0.0,
            instructions: None,
            peak_mb: 0,
            outcome: None,
            commit: None,
            bytes_freed: None,
            operation_id: None,
            build_reason: None,
            build_for: None,
            base: None,
            disk: None,
            waiting_for: None,
            refusal: None,
            compile_units: Vec::new(),
        }
    }

    /// The ledger uses the sample's interval to select the verb's build and test commands.
    #[must_use]
    pub fn disk_sample(
        mut self,
        verb: &str,
        started: Timestamp,
        peak_memory_bytes: Option<u64>,
        disk: DiskObservation,
    ) -> Self {
        "disk-sample".clone_into(&mut self.verb);
        self.family = Some(verb.to_owned());
        self.wall_s = self.at.seconds_since(started).max(0.0);
        self.peak_mb = peak_memory_bytes.map_or(0, |bytes| bytes.div_ceil(1024 * 1024));
        self.disk = Some(disk);
        self
    }
}

/// The verb of the record a landing leaves when it ends without landing. Its class is `land`, its
/// family is the reason, such as `failed-checks`, and it carries no outcome, time or cost: the
/// landing's commands have records of their own.
pub const LAND_REFUSAL: &str = "land-refusal";

/// What refused a landing: the failed checks, the files its rebase conflicted in, or the request
/// that the hub or the remote did not answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandRefusal {
    /// Up to [`LandRefusal::MOST`] failed checks. A product that did not build is listed by its
    /// name, which has no colon.
    #[serde(default)]
    pub checks: Vec<String>,
    /// Those of `checks` that also fail at the landing's base, without its change.
    #[serde(default)]
    pub fails_at_base: Vec<String>,
    /// Up to [`LandRefusal::MOST`] files that the landing's rebase conflicted in.
    #[serde(default)]
    pub conflicts: Vec<String>,
    /// What an `unreachable` landing was doing when it ended, in up to
    /// [`LandRefusal::MOST_CHARS`] characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    /// The names of the lints and compiler error codes that the failed checks and builds
    /// reported, up to [`LandRefusal::MOST`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lints: Vec<String>,
}

impl LandRefusal {
    /// The most checks, and the most conflicted files, a record names.
    pub const MOST: usize = 10;

    /// The most characters of the stage that a record keeps.
    pub const MOST_CHARS: usize = 300;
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
    /// minimum means none of the probes produced a reading. A cloud session also sends its volume
    /// size and the build packs it took from the mirror. Cloud `start` records only its pack
    /// observation. An empty list means no pack was taken, and an absent list means it is unknown.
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
    /// Age of the pack's commit when it was unpacked, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_seconds: Option<u64>,
    pub bytes: u64,
    /// Taken before a build, not at the session's start.
    #[serde(default)]
    pub refresh: bool,
    /// The folders of the pack left out for lack of disk space.
    #[serde(default)]
    pub omitted: Vec<String>,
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
