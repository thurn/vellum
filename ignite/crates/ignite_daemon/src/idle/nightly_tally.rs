use std::fmt::Write as _;

use super::scheduled::Ran;
use ignite_core::explore::Completion;
use ignite_core::protocol::Outcome;
use ignite_core::tipround::native::Request;

const MAX_EMPTY_REASONS: usize = 3;
const MAX_EMPTY_REASON_CHARS: usize = 120;
const MAX_FAILED_NAMES: usize = 3;

#[derive(Default)]
pub(super) struct NightlyTally {
    pub charged_s: f64,
    pub batches: usize,
    failing: usize,
    failed: Vec<String>,
    empty: usize,
    empty_s: f64,
    empty_reasons: Vec<String>,
    explored: bool,
    saved_assignments: usize,
    saved_s: f64,
}

impl NightlyTally {
    pub(super) fn record(&mut self, ran: &Ran, exploration_s: Option<f64>) {
        self.charged_s += ran.cpu_s;
        if let Some(elapsed) = exploration_s {
            self.explored = true;
            if ran.used_saved_checks {
                self.saved_assignments += 1;
                self.saved_s += elapsed;
            }
        }
        if let Some(outcome) = ran.outcome {
            self.batches += 1;
            self.failing += usize::from(outcome == Outcome::Fail);
            if outcome == Outcome::Fail {
                for check in &ran.failed {
                    if !self.failed.contains(check) {
                        self.failed.push(check.clone());
                    }
                }
            }
            return;
        }
        self.empty += 1;
        self.empty_s += ran.cpu_s;
        if self.empty_reasons.len() < MAX_EMPTY_REASONS {
            self.empty_reasons.push(bound_reason(
                ran.why.as_deref().unwrap_or("no reason recorded"),
            ));
        }
    }

    pub(super) fn summary(&self) -> String {
        let executed_s = (self.charged_s - self.empty_s).max(0.);
        let mut base = format!(
            "{} batches with a result ({} with failures{}) used {executed_s:.0} CPU seconds",
            self.batches,
            self.failing,
            named(&self.failed, ": ")
        );
        if self.empty > 0 {
            let noun = if self.empty == 1 { "run" } else { "runs" };
            let omitted = self.empty - self.empty_reasons.len();
            let mut reasons = self.empty_reasons.join("; ");
            if omitted > 0 {
                reasons = format!("{reasons}; and {omitted} more");
            }
            let _ = write!(
                base,
                "; {} {noun} without a result used {:.0} CPU seconds ({reasons}), {:.0} CPU seconds charged total",
                self.empty, self.empty_s, self.charged_s
            );
        }
        if self.explored {
            let noun = if self.saved_assignments == 1 {
                "assignment"
            } else {
                "assignments"
            };
            let _ = write!(
                base,
                ". {} {noun} started with saved checks and took {:.0} seconds of wall time",
                self.saved_assignments, self.saved_s
            );
        }
        base
    }
}

/// The checks a run's result says failed, each once: an exploration's findings, or the
/// failures of a matrix's report.
pub(super) fn failed_checks(result: &Completion) -> Vec<String> {
    let mut checks: Vec<_> = result.finds.iter().map(|find| &find.check).collect();
    if let Some(Request::Report {
        failed, failures, ..
    }) = &result.report
    {
        checks.extend(failed);
        checks.extend(failures.iter().map(|failure| &failure.key.check));
    }
    let mut names: Vec<String> = Vec::new();
    for check in checks {
        if !names.iter().any(|name| name == check.as_str()) {
            names.push(check.as_str().to_owned());
        }
    }
    names
}

/// `lead` and then the first few of `checks`, with a count of the rest. Empty when there are
/// none, which a matrix report that only counts its findings can leave.
pub(super) fn named(checks: &[String], lead: &str) -> String {
    if checks.is_empty() {
        return String::new();
    }
    let shown: Vec<_> = checks
        .iter()
        .take(MAX_FAILED_NAMES)
        .map(|check| bound_reason(check))
        .collect();
    let mut text = format!("{lead}{}", shown.join(", "));
    if checks.len() > shown.len() {
        let _ = write!(text, " and {} more", checks.len() - shown.len());
    }
    text
}

pub(super) fn bound_reason(raw: &str) -> String {
    let single_line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = single_line.chars();
    let mut prefix: String = chars.by_ref().take(MAX_EMPTY_REASON_CHARS).collect();
    if chars.next().is_some() {
        for _ in 0..3 {
            prefix.pop();
        }
        prefix.push_str("...");
    }
    prefix
}
