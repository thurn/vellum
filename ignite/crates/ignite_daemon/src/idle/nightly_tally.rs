use super::scheduled::Ran;
use ignite_core::protocol::Outcome;

const MAX_EMPTY_REASONS: usize = 3;
const MAX_EMPTY_REASON_CHARS: usize = 120;

#[derive(Default)]
pub(super) struct NightlyTally {
    pub charged_s: f64,
    pub batches: usize,
    failing: usize,
    empty: usize,
    empty_s: f64,
    empty_reasons: Vec<String>,
}

impl NightlyTally {
    pub(super) fn record(&mut self, ran: &Ran) {
        self.charged_s += ran.cpu_s;
        if let Some(outcome) = ran.outcome {
            self.batches += 1;
            self.failing += usize::from(outcome == Outcome::Fail);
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
        let base = format!(
            "{} batches with a result ({} with failures) used {executed_s:.0} CPU seconds",
            self.batches, self.failing
        );
        if self.empty == 0 {
            return base;
        }
        let noun = if self.empty == 1 { "run" } else { "runs" };
        let omitted = self.empty - self.empty_reasons.len();
        let mut reasons = self.empty_reasons.join("; ");
        if omitted > 0 {
            reasons = format!("{reasons}; and {omitted} more");
        }
        format!(
            "{base}; {} {noun} without a result used {:.0} CPU seconds ({reasons}), {:.0} CPU seconds charged total",
            self.empty, self.empty_s, self.charged_s
        )
    }
}

fn bound_reason(raw: &str) -> String {
    let single_line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = single_line.chars();
    let prefix: String = chars.by_ref().take(MAX_EMPTY_REASON_CHARS).collect();
    if chars.next().is_some() {
        format!("{prefix}...")
    } else {
        prefix
    }
}
