//! The limits on audit frames that `data/client/gates.json` holds.

use crate::recordings;
use crate::runner::{Outcome, fixture_median_by};

/// Limits on audit frames other than visibility-only ticks. A longer flight entails more
/// visibility samples at the same replay cadence. The budget holds full frame checks and
/// fault diagnostics to a fixed count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The median audit frame count over the tests of the recorded fixtures.
    pub median_audit_frames: usize,
    /// The most audit frames any one test evaluates.
    pub most_audit_frames: usize,
}

impl Limits {
    /// The limits as `data/client/gates.json` holds them.
    ///
    /// # Errors
    ///
    /// When the file cannot be read, or its `tests` object lacks either limit.
    pub fn read() -> Result<Self, String> {
        let path = recordings::root().join("data/client/gates.json");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let gates: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let limit = |key: &str| {
            gates["tests"][key]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or_else(|| format!("{}: `tests.{key}` is not a count", path.display()))
        };
        Ok(Self {
            median_audit_frames: limit("median_audit_frames")?,
            most_audit_frames: limit("most_audit_frames")?,
        })
    }

    /// What is over the limits in `outcomes`, one sentence each; empty when nothing is. Tests
    /// that could not run are left out. The median is held only when `outcomes` are every test.
    #[must_use]
    pub fn over(&self, outcomes: &[Outcome], every_test: bool) -> Vec<String> {
        let mut over = Vec::new();
        let median = fixture_median_by(outcomes, Outcome::audit_frames);
        if let Some(median) = median.filter(|m| every_test && *m > self.median_audit_frames) {
            over.push(format!(
                "the median recorded fixture test evaluates {median} audit frames, over the \
                 limit of {} in data/client/gates.json (tests.median_audit_frames)",
                self.median_audit_frames
            ));
        }
        let costliest = outcomes
            .iter()
            .filter(|outcome| outcome.error.is_none())
            .max_by_key(|outcome| outcome.audit_frames());
        if let Some(costliest) =
            costliest.filter(|outcome| outcome.audit_frames() > self.most_audit_frames)
        {
            over.push(format!(
                "{} evaluates {} audit frames, over the limit of {} in data/client/gates.json \
                 (tests.most_audit_frames)",
                costliest.test.name(),
                costliest.audit_frames(),
                self.most_audit_frames
            ));
        }
        over
    }
}
