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

/// What replaces the middle of a text that [`Completion::fit`] shortened.
const CUT: &str = "\n[... cut to fit the hub's request limit ...]\n";

/// [`Completion::fit`] shortens each text to no less than this before it drops whole reports.
const MIN_TEXT: usize = 256;

impl Completion {
    /// Makes the [`AuditRequest::Finish`] request that carries this result at most `limit`
    /// bytes long, so that the hub cannot refuse it for its size. The outputs of the failures
    /// lose their middle first: the start says where and why a check failed, and the end is
    /// what the run said last. Only when short outputs are still too much are the last
    /// failures left out; a later batch finds those again.
    pub fn fit(&mut self, limit: usize) {
        let failed = match &self.report {
            Some(crate::tipround::native::Request::Report { failures, .. }) => failures.len(),
            _ => 0,
        };
        // Twice an even share of the limit, which the first pass halves.
        let share = limit / (self.finds.len() + failed).max(1);
        let mut cap = share.max(MIN_TEXT).saturating_mul(2);
        while self.request_len() > limit && cap > MIN_TEXT {
            cap = (cap / 2).max(MIN_TEXT);
            for find in &mut self.finds {
                shorten(&mut find.output, cap);
            }
            if let Some(crate::tipround::native::Request::Report {
                failures,
                incomplete,
                ..
            }) = &mut self.report
            {
                for failure in failures {
                    shorten(&mut failure.output, cap);
                }
                if let Some(why) = incomplete {
                    shorten(why, cap);
                }
            }
        }
        loop {
            let len = self.request_len();
            if len <= limit {
                return;
            }
            // One failure stays, since the hub refuses a failed batch that names none.
            let fewer =
                |count: usize| (count.saturating_mul(limit) / len).clamp(1, count.max(2) - 1);
            let listed = match &mut self.report {
                Some(crate::tipround::native::Request::Report { failures, .. }) => Some(failures),
                _ => None,
            };
            if self.finds.len() > 1 {
                self.finds.truncate(fewer(self.finds.len()));
            } else if let Some(failures) = listed.filter(|failures| failures.len() > 1) {
                failures.truncate(fewer(failures.len()));
            } else {
                return;
            }
        }
    }

    /// The length of the request as the clients send it.
    fn request_len(&self) -> usize {
        let around = r#"{"finish":}"#.len();
        serde_json::to_vec(self).map_or(0, |body| body.len() + around)
    }
}

/// Cuts the middle out of a `text` longer than `cap` bytes, keeping a quarter of `cap` from
/// its start and the rest from its end.
fn shorten(text: &mut String, cap: usize) {
    if text.len() <= cap + CUT.len() {
        return;
    }
    let mut head = cap / 4;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - (cap - cap / 4);
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    text.replace_range(head..tail, CUT);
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
