//! Product builds and their landing tree leases on the host protocol.
use super::{
    Class, Commit, Deserialize, Handle, HostCall, PathBuf, RequestId, Reserve, Serialize,
    SessionId, TicketId, Timestamp, TreeId, Usage,
};
use crate::protocol::hub::CompileUnit;
use crate::traits::{BuildFor, BuildResult};

/// Whom a build is made for, as [`BuildFor`] on the wire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildWho {
    pub class: Class,
    pub ticket: Option<TicketId>,
    pub session: Option<SessionId>,
    /// Sent only when set, so a call that does not ask reads as it did before the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retry_failure: bool,
    /// Sent only when set, like `retry_failure`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reserve: Option<Reserve>,
    /// Sent only when set, like `retry_failure`. An older daemon builds on one core.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep_cores: Option<u32>,
}

impl From<&BuildFor> for BuildWho {
    fn from(who: &BuildFor) -> BuildWho {
        BuildWho {
            class: who.class,
            ticket: who.ticket.clone(),
            session: who.session.clone(),
            retry_failure: who.retry_failure,
            reserve: who.reserve,
            sweep_cores: who.sweep_cores,
        }
    }
}

impl From<BuildWho> for BuildFor {
    fn from(who: BuildWho) -> BuildFor {
        BuildFor {
            class: who.class,
            ticket: who.ticket,
            session: who.session,
            retry_failure: who.retry_failure,
            reserve: who.reserve,
            sweep_cores: who.sweep_cores,
            family: None,
        }
    }
}

/// `host-build`: makes a product current in a tree (`Builds::ensure_for` in the daemon),
/// joining a build already running for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Build {
    pub handle: Handle,
    pub request_id: RequestId,
    pub first_asked_at: Timestamp,
    pub tree: TreeId,
    pub product: String,
    pub packages: Vec<String>,
    #[serde(rename = "for")]
    pub who: BuildWho,
    /// A second claimed selection to stage for this build. Older daemons build only the first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next_packages: Vec<String>,
    /// Another standalone program needed by the same group of checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_program: Option<String>,
    /// A baseline comparison can build a subset of the package's integration tests.
    /// An older daemon prepares the entire package.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub test_targets: crate::inputs::TestTargets,
    /// A private measurement. An empty selection runs the uninstrumented baseline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_crates: Option<Vec<String>>,
}

/// The answer to `host-build`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum BuildReply {
    /// The build still runs (or waits for cores) after [`MAX_BLOCK_S`] seconds; send the same
    /// call again.
    Waiting {
        #[serde(rename = "for")]
        what: String,
    },
    /// The tree already held the product in this state; nothing ran.
    Current,
    /// A build ran, or was joined, and succeeded.
    Built {
        usage: Usage,
        units: Vec<CompileUnit>,
    },
    /// The build failed; its output is in the file named.
    Failed { output: PathBuf, usage: Usage },
}

impl BuildReply {
    /// The finished answer, or `None` while the build is `waiting`.
    pub fn into_result(self) -> Option<BuildResult> {
        match self {
            BuildReply::Waiting { .. } => None,
            BuildReply::Current => Some(BuildResult::Current),
            BuildReply::Built { usage, units } => Some(BuildResult::Built { usage, units }),
            BuildReply::Failed { output, usage } => Some(BuildResult::Failed { output, usage }),
        }
    }
}

impl From<BuildResult> for BuildReply {
    fn from(result: BuildResult) -> BuildReply {
        match result {
            BuildResult::Current => BuildReply::Current,
            BuildResult::Built { usage, units } => BuildReply::Built { usage, units },
            BuildResult::Failed { output, usage } => BuildReply::Failed { output, usage },
        }
    }
}

impl HostCall for Build {
    const VERB: &'static str = "host-build";
    const SINCE: u32 = 1;
    type Reply = BuildReply;
    fn handle(&self) -> &Handle {
        &self.handle
    }
}

/// `host-leave-build`: the verb process no longer waits for the build of its call `request_id`.
/// The daemon ends the build unless another request waits for it. A build that has ended, or that
/// the daemon does not know, is left as it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaveBuild {
    pub handle: Handle,
    pub request_id: RequestId,
}

impl HostCall for LeaveBuild {
    const VERB: &'static str = "host-leave-build";
    const SINCE: u32 = 7;
    type Reply = Ack;
    fn handle(&self) -> &Handle {
        &self.handle
    }
}

/// The express runner owns its reserved cores and command. The daemon owns its build slot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpressBuild {
    pub handle: Handle,
    pub request_id: RequestId,
    pub tree: PathBuf,
    pub output: PathBuf,
    pub stage: ExpressBuildStage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpressBuildStage {
    Prepare,
    Passed,
    Failed,
}

impl HostCall for ExpressBuild {
    const VERB: &'static str = "host-express-build";
    const SINCE: u32 = 4;
    type Reply = BuildReply;

    fn handle(&self) -> &Handle {
        &self.handle
    }
}

/// `host-lease-landing`: leases a free landing tree checked out at `commit` to the handle. A
/// lease the handle already holds under the same holder at the same commit is returned as is,
/// so a repeated call leases nothing new.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseLanding {
    pub handle: Handle,
    /// Who holds the lease, such as `<machine>:<ticket>` for a landing.
    pub holder: String,
    pub commit: Commit,
    /// Lease only while this many other landing trees stay free (1 for idle work, else 0).
    pub keep_free: u32,
    /// The build products the holder will need, such as a tip family's. Among free trees the
    /// daemon prefers the one that built the most of them nearest `commit`. A daemon that
    /// predates the field ignores it and leases the tree built nearest `commit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
    /// Replay wait priority: `Some(true)` registers the caller as a live waiting replay when
    /// busy and claims the next free tree ahead of fresh background work; `Some(false)` cancels
    /// a pending wait without leasing. `None` is an ordinary lease request. A daemon that
    /// predates the field ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<bool>,
}

/// The answer to `host-lease-landing`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum LeaseLandingReply {
    Leased {
        tree: TreeId,
        path: PathBuf,
        branch: String,
        /// The commit the tree is checked out at.
        at: Commit,
    },
    /// Every landing tree is busy (or too few would stay free); ask again later.
    Busy,
}

impl HostCall for LeaseLanding {
    const VERB: &'static str = "host-lease-landing";
    const SINCE: u32 = 1;
    type Reply = LeaseLandingReply;
    fn handle(&self) -> &Handle {
        &self.handle
    }
}

/// `host-release-landing`: frees a landing tree the handle leased. Releasing a tree that is
/// already free under the handle answers as the first release did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseLanding {
    pub handle: Handle,
    pub tree: TreeId,
    /// The commit the tree's builds now match; `None` when unknown.
    pub built: Option<Commit>,
}

/// The reply to a call that answers nothing but success.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ack {}

impl HostCall for ReleaseLanding {
    const VERB: &'static str = "host-release-landing";
    const SINCE: u32 = 1;
    type Reply = Ack;
    fn handle(&self) -> &Handle {
        &self.handle
    }
}
