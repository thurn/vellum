//! An assignment is an offer of work. Only an execution report can settle it.

use serde::{Deserialize, Serialize};

use super::Lane;
use crate::config::Os;
use crate::ids::{Commit, TicketId};
use crate::protocol::Outcome;
use crate::protocol::hub::{ExplorationFind, ResultKey};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assignment {
    pub id: i64,
    pub commit: Commit,
    pub lane: Lane,
    pub family: String,
    #[serde(default)]
    pub omitted: Option<ResultKey>,
    #[serde(default)]
    pub ticket: Option<TicketId>,
    #[serde(default)]
    pub max_cpu_s: Option<u32>,
    #[serde(default)]
    pub expires: Option<crate::time::Timestamp>,
    #[serde(default)]
    pub matrix: Option<crate::tipround::native::Coverage>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Completion {
    pub id: i64,
    /// CPU used by supervised commands, including builds, never queueing or sleep.
    pub cpu_s: f64,
    /// A result requires the selected inputs to have run. Preemptions have no result.
    #[serde(default)]
    pub outcome: Option<Outcome>,
    #[serde(default)]
    pub finds: Vec<ExplorationFind>,
    #[serde(default)]
    pub report: Option<crate::tipround::native::Request>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuditRequest {
    Health,
    Status,
    Credits,
    Poll {
        master: Commit,
        os: Os,
        cores: u32,
        available: Vec<String>,
    },
    Finish(Completion),
    Nightly {
        ticket: TicketId,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuditReply {
    pub assigned: Option<Assignment>,
    pub overdue: bool,
    pub enabled: bool,
    pub healthy: bool,
    pub samples: i64,
    pub sampled_failures: i64,
    pub sampled_population: i64,
    pub weighted_failure_rate: Option<f64>,
    pub credits: Vec<(crate::ids::CheckName, TicketId, crate::time::Timestamp)>,
    pub debt_cpu_s: f64,
    pub matrix_cpu_s: f64,
    pub matrix_shortfall_s: f64,
    pub nightly_cpu_s: f64,
    pub nightly_shortfall_s: f64,
}
