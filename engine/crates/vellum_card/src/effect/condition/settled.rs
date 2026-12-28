//! Conditions whose answer the event that triggered an ability settles.

use super::Condition;
use crate::effect::Objects;
use crate::filter::Filter;

impl Condition {
    /// Whether this asks only about the event that made an ability trigger, which nothing later
    /// changes. An intervening "if" is checked again as the ability resolves (see [CR 603.4]:
    /// "If the ability triggers, it checks the stated condition again as it resolves"), and the
    /// answer to such a question is then the same.
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    pub const fn settled_by_event(&self) -> bool {
        matches!(
            self,
            Condition::FirstCountersThisTurn(_)
                | Condition::FirstTimeTappedThisTurn(_)
                | Condition::FirstCountersOfKindThisTurn(..)
                | Condition::EnteredOrCastFromYour(_)
                | Condition::ChoseOtherRingBearer
                | Condition::ActivationCostHasX
                // What damaged it this turn stays true, and once it has died nothing else says it.
                | Condition::Is(
                    Objects::TriggeredOn,
                    Filter::DealtDamageByMatchingThisTurn(_)
                )
                | Condition::Not(
                    Condition::FirstCountersThisTurn(_)
                        | Condition::FirstTimeTappedThisTurn(_)
                        | Condition::FirstCountersOfKindThisTurn(..)
                        | Condition::EnteredOrCastFromYour(_)
                        | Condition::ChoseOtherRingBearer
                        | Condition::ActivationCostHasX
                )
        )
    }
}
