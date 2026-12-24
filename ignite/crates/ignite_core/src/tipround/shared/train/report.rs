use std::fmt::{self, Write as _};

use serde::{Deserialize, Serialize};

use crate::config::Os;
use crate::ids::{CheckName, Commit};
use crate::protocol::hub::ResultKey;
use crate::shutdown::local_text;
use crate::time::{Timestamp, pacific_offset_minutes};

use super::{BranchDisposition, Disposition, Phase, Record, Rollback, RoundOutcome};

/// An operator's view of the latest train, including decisions that still need
/// work after that train completed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub latest: Option<Record>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub_lag: Option<HubLag>,
    pub wait_hours: Option<f64>,
    pub pending_boundary: Option<Timestamp>,
    pub next_boundary: Option<Timestamp>,
    pub rollback: Option<Rollback>,
    #[serde(default)]
    pub progress: Vec<PlatformProgress>,
    pub missing_evidence: Vec<MissingEvidence>,
    pub dispositions: Vec<BranchDecision>,
    /// For each check family, how long its least recently verified check has gone without a
    /// result, which shows whether the checks trains defer still get a verdict within a day.
    /// Absent from an older hub, or before upkeep first measures it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict_ages: Option<VerdictAges>,
    /// When the latest train should have promoted, `[train] deadline_minutes` after its cut.
    /// Absent with no deadline, and from an older hub.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<Timestamp>,
}

/// The oldest `master` verdict of each check family, as upkeep last measured it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerdictAges {
    /// When upkeep measured them.
    pub measured_at: Timestamp,
    /// One entry per family the shipped train listed, the oldest first.
    pub families: Vec<FamilyVerdictAge>,
}

/// One family's oldest verdict: among the checks the newest promoted train listed at the
/// shipped `master` that still have a cached result, the check whose verdict is oldest (see
/// `ignite_store::hub::verdict_ages`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyVerdictAge {
    pub family: String,
    pub check: CheckName,
    /// When the wait for a verdict began. A promotion that reuses a cached result or
    /// restores a previously absent check starts the wait at promotion time.
    pub newest: Timestamp,
    /// How many of the family's listed checks have a cached result.
    pub checks: usize,
}

/// How long a check may go without a verdict at some `master` before the figure is marked.
pub const VERDICT_BOUND_HOURS: f64 = 24.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubLag {
    pub hub: Commit,
    pub release: Commit,
    pub since: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformProgress {
    pub platform: Os,
    pub last_round: Option<RoundOutcome>,
    pub verdicts_at: Option<Timestamp>,
    /// When the platform's round last posted a part of its verdicts during this generation
    /// (see [`super::partial`]). `None` for a daemon that reports only at the end of a round.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posted_at: Option<Timestamp>,
    pub verdicts_per_hour: usize,
    pub estimated_finish: Option<Timestamp>,
    /// The platform's evidence for the generation: its obligations, their verdicts, and the
    /// listed checks deferred until after `master` moves. Zero before it reports.
    #[serde(default)]
    pub required: usize,
    #[serde(default)]
    pub passed: usize,
    #[serde(default)]
    pub failed: usize,
    #[serde(default)]
    pub deferred: usize,
}

impl PlatformProgress {
    pub fn without_verdict(&self) -> usize {
        self.required.saturating_sub(self.passed + self.failed)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingEvidence {
    pub platform: Os,
    pub host: Option<String>,
    pub listing_incomplete: bool,
    pub without_verdict: usize,
    pub failed: usize,
    pub missing_examples: Vec<ResultKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchDecision {
    #[serde(flatten)]
    pub disposition: Disposition,
    pub excluded: bool,
}

impl Report {
    fn progress_line(&self, progress: &PlatformProgress) -> String {
        let mut line = format!("  {}. ", progress.platform.as_str());
        if let Some(round) = &progress.last_round {
            let result = round.error.as_deref().unwrap_or("ok");
            let _ = write!(
                line,
                "Last round ended {} ({result}). {} ran, {} cached, {} verdicts. ",
                pacific(round.ended_at),
                round.ran,
                round.cached,
                round.verdicts
            );
        } else {
            line.push_str("No round reported. ");
        }
        if progress.required + progress.deferred > 0 {
            let _ = write!(
                line,
                "{} required, {} passed, {} failed, {} without a verdict, {} deferred. ",
                progress.required,
                progress.passed,
                progress.failed,
                progress.without_verdict(),
                progress.deferred
            );
        }
        if let Some(at) = progress.verdicts_at {
            let _ = write!(line, "Last progress {}. ", pacific(at));
        }
        if let Some(at) = progress.posted_at {
            let _ = write!(line, "Last posted {}. ", pacific(at));
        }
        let _ = write!(
            line,
            "{} verdicts/hour over the last hour.",
            progress.verdicts_per_hour
        );
        if let Some(finish) = progress.estimated_finish {
            let _ = write!(line, " Estimated finish {}", pacific(finish));
            if self.next_boundary.is_some_and(|boundary| finish > boundary) {
                line.push_str(" (after the next boundary)");
            }
            line.push('.');
        } else if self.missing_evidence.iter().any(|m| {
            m.platform == progress.platform && (m.without_verdict > 0 || m.listing_incomplete)
        }) {
            line.push_str(" No finish estimate.");
        }
        line
    }

    /// The train's elapsed time against its deadline, while it is active.
    pub fn deadline_text(&self, train: &Record) -> Option<String> {
        let deadline = self.deadline?;
        let elapsed = self.wait_hours? * 60.0;
        let allowed = deadline.seconds_since(train.started_at) / 60.0;
        Some(if elapsed >= allowed {
            format!(
                "Past its deadline of {} by {:.0} min: {elapsed:.0} of {allowed:.0} min since \
                 the cut. It forces only builds, protected, edited and failing checks.",
                pacific(deadline),
                elapsed - allowed
            )
        } else {
            format!(
                "Deadline {}: {elapsed:.0} of {allowed:.0} min since the cut.",
                pacific(deadline)
            )
        })
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(train) = &self.latest {
            let mut line = format!(
                "Release train {} is {}. Cut {} at {}. Head {} (generation {}).",
                train.pin.train.0,
                train.phase,
                train.cut,
                pacific(train.cutoff),
                train.pin.head,
                train.pin.generation
            );
            if let Some(hours) = self.wait_hours {
                let _ = write!(line, " Active for {hours:.2} h.");
            }
            lines.push(line);
            if let Some(text) = self.deadline_text(train) {
                lines.push(format!("  {text}"));
            }
            if let Some(lag) = &self.hub_lag {
                lines.push(format!(
                    "  The hub runs {} and has been behind the Ignite release (now {}) since {}.",
                    lag.hub,
                    lag.release,
                    pacific(lag.since)
                ));
            }
            if let Some(reason) = &train.blocked {
                lines.push(format!("  Blocked by {reason}"));
            }
            let owed = train.owed_lines(self.dispositions.iter().map(|entry| &entry.disposition));
            lines.extend(owed.into_iter().map(|line| format!("  {line}")));
        } else {
            lines.push("No release train has been cut.".into());
        }
        if let Some(boundary) = self.pending_boundary {
            lines.push(format!("  Pending boundary {}", pacific(boundary)));
        }
        if let Some(boundary) = self.next_boundary {
            lines.push(format!("  Next scheduled boundary {}", pacific(boundary)));
        }
        for progress in &self.progress {
            lines.push(self.progress_line(progress));
        }
        for missing in &self.missing_evidence {
            let host = missing.host.as_deref().unwrap_or(missing.platform.as_str());
            let listing = if missing.listing_incomplete {
                "listing incomplete, "
            } else {
                ""
            };
            let mut line = format!(
                "  Evidence for {host} ({listing}{} without a verdict, {} failed).",
                missing.without_verdict, missing.failed
            );
            if !missing.missing_examples.is_empty() {
                let checks = missing
                    .missing_examples
                    .iter()
                    .map(|key| key.check.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = write!(line, " Waiting for {checks}.");
            }
            lines.push(line);
        }
        if let Some(ages) = &self.verdict_ages {
            lines.extend(ages.lines());
        }
        for entry in &self.dispositions {
            let d = &entry.disposition;
            let excluded = if entry.excluded { " (excluded)" } else { "" };
            lines.push(format!(
                "  {}{excluded}, owner {}. Train {}. Staging {}.",
                d.source, d.owner, d.train, d.staging
            ));
            if let Some(replacement) = &d.verified_replacement {
                lines.push(format!("    Verified replacement {replacement}"));
            }
        }
        lines
    }
}

impl VerdictAges {
    /// The families whose oldest verdict passes [`VERDICT_BOUND_HOURS`], and the oldest family
    /// otherwise, as of the measurement.
    fn lines(&self) -> Vec<String> {
        let hours = |age: &FamilyVerdictAge| self.measured_at.seconds_since(age.newest) / 3600.0;
        let late: Vec<&FamilyVerdictAge> = self
            .families
            .iter()
            .filter(|age| hours(age) > VERDICT_BOUND_HOURS)
            .collect();
        let shown = if late.is_empty() {
            self.families.first().into_iter().collect()
        } else {
            late
        };
        let mut lines = Vec::new();
        for age in shown {
            let over = if hours(age) > VERDICT_BOUND_HOURS {
                ", over the 24-hour bound"
            } else {
                ""
            };
            lines.push(format!(
                "  Oldest master verdict in {}: {} at {} ({:.1} h old{over}; measured {}).",
                age.family,
                age.check,
                pacific(age.newest),
                hours(age),
                pacific(self.measured_at)
            ));
        }
        lines
    }
}

fn pacific(time: Timestamp) -> String {
    format!("{} Pacific", local_text(time, pacific_offset_minutes(time)))
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Preparing => "preparing",
            Self::Verifying => "verifying",
            Self::Repairing => "repairing",
            Self::Promoting => "promoting",
            Self::Reconciling => "reconciling",
            Self::Complete => "complete",
        })
    }
}

impl fmt::Display for BranchDisposition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => f.write_str("pending"),
            Self::Retained => f.write_str("retained"),
            Self::Removed(commit) => write!(f, "removed by {commit}"),
            Self::Applied(commit) => write!(f, "applied as {commit}"),
            Self::Equivalent(commit) => write!(f, "equivalent at {commit}"),
            Self::Adaptation(ticket) => write!(f, "awaiting adaptation {ticket}"),
            Self::IntentionalDifference(reason) => write!(f, "intentionally differs ({reason})"),
        }
    }
}
