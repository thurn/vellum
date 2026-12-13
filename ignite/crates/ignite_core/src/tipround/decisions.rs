//! Exact check decisions for diagnosing a landing failure.

use std::collections::HashSet;
use std::hash::BuildHasher;

use serde::{Deserialize, Serialize};

use crate::ids::Commit;
use crate::protocol::hub::ResultKey;

/// The most exact decisions carried in one round record.
pub const ROUND_DECISION_LIMIT: usize = 128;

/// The initial decision for a listed check at this round's commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckDecision {
    pub key: ResultKey,
    pub decision: Decision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    ReusedPass,
    OutsideRunnableSet,
    AfterPromotion,
}

/// A complete listing must come from the prefix being promoted. Passes may be
/// cached or fresh, but each must match the prefix's check name, platform and input
/// hash. A missing family or failed listing gives `None`. An empty list cannot
/// prove that a prefix passed. The diagnostic sample of decisions is insufficient.
pub fn prefix_has_exact_evidence(
    prefix: &Commit,
    listed_at: &Commit,
    required: Option<&[ResultKey]>,
    passed: &HashSet<ResultKey, impl BuildHasher>,
) -> bool {
    prefix == listed_at
        && required
            .is_some_and(|keys| !keys.is_empty() && keys.iter().all(|key| passed.contains(key)))
}
