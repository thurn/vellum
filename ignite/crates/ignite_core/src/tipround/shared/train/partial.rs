//! The verdicts a canonical verifier posts while its train round runs.
//!
//! A round used to report its evidence only when it ended. The first macOS round of release
//! train 7 ran from 1:28 to 2:42 PM Pacific on December 17 and stored 80,653 verdicts at its end,
//! but upkeep saw no progress for 72 minutes and filed a stall ticket for a platform that was
//! working. Now the round posts [`Part`]s at least every [`EVERY_SECONDS`]: the obligations it
//! listed and the passes it has, appended to the generation's stored evidence. A part with no
//! keys still says the round is alive, and the hub records when each platform last posted one.
//!
//! A failure is posted at once rather than at the next interval, so that upkeep files its repair
//! ticket while the round runs. On release train 7 a check failed at 3:09 PM, its round reported
//! the failure only at about 3:48 PM, and the repair ticket was filed only at 3:58 PM.

use serde::{Deserialize, Serialize};

use crate::ids::InputHash;
use crate::protocol::hub::ResultKey;

/// How often a round posts a part: well under the ten minutes the hub may wait for one.
pub const EVERY_SECONDS: u64 = 5 * 60;

/// The most keys one part carries, in `required`, `passed` and `failed` together. A part of 10,000 keys
/// is about 1.5 MB of JSON, and a first macOS round lists over 80,000 obligations.
pub const PART_KEYS: usize = 10_000;

/// One bounded part of a platform's evidence. The hub adds `required` to the platform's
/// obligations, `passed` to its passes and `failed` to its failures. Every key in `passed` and
/// `failed` must be required by then, so a round posts its obligations before their verdicts. A
/// part never completes the platform: the round's final evidence does, and it must contain every
/// key a part carried. An older hub ignores `failed`, and the final evidence still reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// The policy the round verifies under. The hub refuses a part for another policy.
    pub policy_hash: InputHash,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required: Vec<ResultKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passed: Vec<ResultKey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<ResultKey>,
}

impl Part {
    /// Whether the part only says that the round is alive.
    pub fn is_empty(&self) -> bool {
        self.required.is_empty() && self.passed.is_empty() && self.failed.is_empty()
    }
}
