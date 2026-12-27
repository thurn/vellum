//! How long a train may verify, and which changes to that wait for the next train.
//!
//! Release train 52 was cut at 8:00 PM Pacific on December 26, 2026 with a 30-minute budget. At
//! 8:41 PM a landing on `staging` published full validation. The running train started over
//! with 622,553 required checks, then 1,762,847, and none deferred. The old budget came back at
//! 11:14 AM the next day, under which the train required 1,218, and it shipped at 12:26 PM. So a policy that asks a train to verify more applies from the next cut, and one
//! that asks for less applies at once, because that is how an operator frees a stuck train.

use serde::{Deserialize, Serialize};

use super::super::Policy;

/// The two settings that bound a train's verification. Zero in either means no bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    /// `[train] verify_minutes`.
    pub verify_minutes: u32,
    /// `[train] deadline_minutes`.
    pub deadline_minutes: u32,
}

impl Budget {
    /// Whether every listed check is required, as `config::Train::full_validation` says.
    #[must_use]
    pub fn full(self) -> bool {
        self.verify_minutes == 0 && self.deadline_minutes == 0
    }

    /// Whether a train under `self` must verify more than one under `other`. The deadline alone
    /// does not count unless removing it makes validation full: it says when a train stops
    /// waiting, and changing it keeps the train's evidence.
    #[must_use]
    pub fn verifies_more_than(self, other: Self) -> bool {
        let longer = other.verify_minutes != 0
            && (self.verify_minutes == 0 || self.verify_minutes > other.verify_minutes);
        longer || (self.full() && !other.full())
    }
}

impl Policy {
    /// The policy's budget, or `None` with trains off or from a daemon that did not publish
    /// `verify_minutes`.
    #[must_use]
    pub fn budget(&self) -> Option<Budget> {
        Some(Budget {
            verify_minutes: self.verify_minutes?,
            deadline_minutes: self.train.as_ref()?.deadline_minutes,
        })
    }

    /// This policy with `budget` in place of its own.
    #[must_use]
    pub fn with_budget(&self, budget: Budget) -> Self {
        let mut policy = self.clone();
        policy.verify_minutes = Some(budget.verify_minutes);
        policy.full_train = budget.full();
        if let Some(settings) = &mut policy.train {
            settings.deadline_minutes = budget.deadline_minutes;
        }
        policy
    }
}

#[cfg(test)]
mod tests {
    use super::Budget;

    #[test]
    fn only_a_longer_verification_asks_for_more() {
        let budget = |verify_minutes, deadline_minutes| Budget {
            verify_minutes,
            deadline_minutes,
        };
        let live = budget(30, 150);
        for more in [budget(0, 0), budget(0, 150), budget(60, 150)] {
            assert!(more.verifies_more_than(live), "{more:?}");
            assert!(!live.verifies_more_than(more), "{more:?}");
        }
        for same in [live, budget(30, 300), budget(30, 0)] {
            assert!(!same.verifies_more_than(live), "{same:?}");
        }
        assert!(budget(0, 0).verifies_more_than(budget(0, 150)));
    }
}
