use std::fmt::{self, Write as _};

use serde::{Deserialize, Serialize};

use crate::config::Os;
use crate::ids::Commit;
use crate::protocol::hub::ResultKey;
use crate::shutdown::local_text;
use crate::time::{Timestamp, pacific_offset_minutes};

use super::{BranchDisposition, Disposition, Phase, Record, Rollback};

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
    pub missing_evidence: Vec<MissingEvidence>,
    pub dispositions: Vec<BranchDecision>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubLag {
    pub hub: Commit,
    pub release: Commit,
    pub since: Timestamp,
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
        } else {
            lines.push("No release train has been cut.".into());
        }
        if let Some(boundary) = self.pending_boundary {
            lines.push(format!("  Pending boundary {}", pacific(boundary)));
        }
        if let Some(boundary) = self.next_boundary {
            lines.push(format!("  Next scheduled boundary {}", pacific(boundary)));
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
