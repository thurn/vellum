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
    /// The machine stopped the run to give its landing tree to a landing or a tip round. A
    /// stopped run has no outcome, and its CPU stays unpaid.
    #[serde(default)]
    pub stopped: bool,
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
    /// Omitted-check samples drawn at the promoted `master`, executed or not.
    pub drawn: i64,
    /// Persistent runs assigned in the last 24 hours.
    pub recent: RecentRuns,
    /// Why a nightly ticket got no batch although its allocation is not finished. A reply
    /// with neither an assignment nor this means the allocation is finished.
    pub declined: Option<String>,
}

/// What became of the persistent runs assigned in the last 24 hours. Only an executed run
/// measures anything; the others say why the debt is unpaid.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentRuns {
    /// Runs that reported a pass or a failure.
    pub executed: i64,
    /// CPU seconds the executed runs used.
    pub cpu_s: f64,
    /// Runs that ended without using any CPU: no landing tree was free, or the family
    /// had nothing to run.
    pub unstarted: i64,
    /// Runs that ended without a result after using CPU, such as a failed build, and runs the
    /// machine stopped so that a landing or a tip round could take their landing tree.
    pub stopped: i64,
}

impl AuditReply {
    /// The text of `ignite audit --status`. It says "unmeasured" when work was due and no
    /// run measured it, and "none due" when no lane had work to run, which a zero sample
    /// count alone cannot tell apart.
    pub fn status_text(&self) -> String {
        let recent = &self.recent;
        let runs = if recent.executed > 0 {
            format!(
                "Last 24 hours: {} runs executed using {:.1} CPU seconds",
                recent.executed, recent.cpu_s
            )
        } else if self.debt_cpu_s >= 1.0 {
            "Unmeasured: no run executed in the last 24 hours".to_owned()
        } else {
            "None due: no run executed in the last 24 hours".to_owned()
        };
        let samples = if self.samples > 0 {
            format!(
                "{} failures in {} executed samples. Represented population {}. Weighted failure rate {}.",
                self.sampled_failures,
                self.samples,
                self.sampled_population,
                self.weighted_failure_rate
                    .map_or_else(|| "unknown".into(), |v| format!("{:.2}%", 100. * v)),
            )
        } else if self.drawn > 0 {
            format!(
                "Omitted checks unmeasured: {} samples drawn at the promoted master, none executed.",
                self.drawn
            )
        } else {
            "Omitted checks none due: the promoted master has no saved list of the checks its gate skipped."
                .to_owned()
        };
        [
            format!(
                "Persistent audits {}. Debt {:.1} CPU seconds. {}",
                if self.enabled { "enabled" } else { "disabled" },
                self.debt_cpu_s,
                if self.overdue {
                    "Gate relaxation suspended for debt older than 24 hours."
                } else {
                    "No overdue debt."
                },
            ),
            format!(
                "{runs}; {} never started (no free landing tree, or nothing to run) and {} stopped without a result.",
                recent.unstarted, recent.stopped
            ),
            samples,
            format!(
                "Latest night used {:.1} CPU seconds with {:.1} unspent, including {:.1} matrix seconds with {:.1} unspent.",
                self.nightly_cpu_s,
                self.nightly_shortfall_s,
                self.matrix_cpu_s,
                self.matrix_shortfall_s
            ),
        ]
        .join("\n")
    }
}
