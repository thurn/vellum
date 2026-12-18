//! What the Checks page and `ignite why` report about builds and repairs.

use serde::{Deserialize, Serialize};

/// A family can share its products with other families. The CPU totals
/// describe all builds of those products, counted once per build record.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct BuildReport {
    pub products: Vec<String>,
    pub reasons: Vec<BuildCost>,
    /// Only a single-product query reports landing commits and compile units.
    pub gate_commits: u32,
    pub gate_builds: u32,
    /// Builds with any compile units before filtering by crate or mode.
    pub builds_with_units: u32,
    pub crates: Vec<CrateCost>,
    pub truncated: bool,
    /// Builds that a check command did not make because the result cache already answered
    /// every check that would have used the product (records of verb `build-skipped`), by the
    /// reason the build would have had. `cpu_s` is an estimate: each skip is priced at the
    /// mean CPU of the product's builds for the same reason in the window, or zero when it has
    /// none.
    pub skipped: Vec<BuildCost>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct BuildCost {
    pub reason: String,
    pub builds: u32,
    pub cpu_s: f64,
    /// One recent example from the builds counted here. Older records have no ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recent_operation_id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct CrateCost {
    pub crate_name: String,
    pub cpu_s: f64,
}

/// Count each check once per ticket close and source. A flaky investigation,
/// a harness change or a close without a fix is neither kind of repair.
#[derive(Default)]
pub struct Repairs {
    pub gate: Counts,
    pub candidate: Counts,
}

#[derive(Default)]
pub struct Counts {
    pub product: u32,
    pub test_only: u32,
}

impl Repairs {
    pub fn add(&mut self, source: &str, outcome: &str, count: u32) {
        let counts = match source {
            "gate" => &mut self.gate,
            "regression" => &mut self.candidate,
            _ => return,
        };
        match outcome {
            "product" => counts.product += count,
            "test-only" => counts.test_only += count,
            _ => {}
        }
    }
}
