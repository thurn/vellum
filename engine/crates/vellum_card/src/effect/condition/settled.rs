//! Conditions whose answer the event that triggered an ability settles.

use super::Condition;
use crate::effect::Objects;
use crate::filter::Filter;

impl Condition {
    /// Whether this is [`Condition::RemovedLoyaltyAtLeast`] or its opposite. The trigger of an
    /// ability with such an intervening "if" keeps the number of counters where another trigger on
    /// an activation keeps the activated ability's place on the stack, so the effect can't name
    /// that ability, as "copy it" does.
    pub const fn asks_removed_loyalty(&self) -> bool {
        matches!(
            self,
            Condition::RemovedLoyaltyAtLeast(_)
                | Condition::Not(Condition::RemovedLoyaltyAtLeast(_))
        )
    }

    /// Whether this asks only about the event that made an ability trigger, which nothing later
    /// changes. An intervening "if" is checked again as the ability resolves (see [CR 603.4]:
    /// "If the ability triggers, it checks the stated condition again as it resolves"), and the
    /// answer to such a question is then the same. The same holds of what happened to the ability's
    /// source earlier in the turn ([`Condition::ReceivedCounterThisTurn`]), which nothing undoes
    /// and which the game doesn't keep of a source that has left.
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    pub const fn settled_by_event(&self) -> bool {
        matches!(
            self,
            Condition::FirstCountersThisTurn(_)
                | Condition::FirstTimeTappedThisTurn(_)
                | Condition::FirstCountersOfKindThisTurn(..)
                | Condition::EnteredOrCastFromYour(_)
                | Condition::EnteredWithThisAbility
                | Condition::ChoseOtherRingBearer
                | Condition::ActivationCostHasX
                | Condition::ActivationCostHasTap
                | Condition::RemovedLoyaltyAtLeast(_)
                | Condition::ReceivedCounterThisTurn(_)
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
                        | Condition::EnteredWithThisAbility
                        | Condition::ChoseOtherRingBearer
                        | Condition::ActivationCostHasX
                        | Condition::ActivationCostHasTap
                        | Condition::RemovedLoyaltyAtLeast(_)
                )
        )
    }
}
