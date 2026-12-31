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

    /// Whether this is [`Condition::Sacrificed`] or its opposite, which the rules answer as the
    /// permanent leaves.
    pub const fn asks_sacrificed(&self) -> bool {
        matches!(
            self,
            Condition::Sacrificed(_) | Condition::Not(Condition::Sacrificed(_))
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
                | Condition::EnteredUncast
                | Condition::FoughtAlone(_)
                | Condition::Sacrificed(_)
                | Condition::EnteredWithThisAbility
                | Condition::ChoseOtherRingBearer
                | Condition::ActivationCostHasX
                | Condition::ActivationCostHasTap
                | Condition::AnotherPlayerSpentManaToCast
                | Condition::RemovedLoyaltyAtLeast(_)
                | Condition::ReceivedCounterThisTurn(_)
                // Said of one object, which may have died since. A set of permanents is read again.
                | Condition::FoughtThisTurn(Objects::This | Objects::TriggeredOn)
                | Condition::ReceivedExcessThisTurn(Objects::This | Objects::TriggeredOn)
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
                        | Condition::EnteredUncast
                        | Condition::FoughtAlone(_)
                        | Condition::Sacrificed(_)
                        | Condition::EnteredWithThisAbility
                        | Condition::ChoseOtherRingBearer
                        | Condition::ActivationCostHasX
                        | Condition::ActivationCostHasTap
                        | Condition::AnotherPlayerSpentManaToCast
                        | Condition::RemovedLoyaltyAtLeast(_)
                )
        )
    }

    /// Whether this asks only what was attached to the object an ability triggered on: whether it
    /// was enchanted, equipped or modified. `own` says that the ability triggers only on its own
    /// source, which [`Objects::This`] then names too. Once that object has left the battlefield
    /// the answer can't change, and what was attached to it no longer is, so an ability that
    /// triggers on a departure doesn't ask again as it resolves
    /// ([`crate::Ability::condition_settled_at_trigger`]).
    pub fn asks_what_was_attached(&self, own: bool) -> bool {
        fn is_attachment(filter: &Filter) -> bool {
            if let Filter::AnyOf(parts) = filter {
                parts.iter().all(is_attachment)
            } else {
                matches!(
                    filter,
                    Filter::Enchanted { .. }
                        | Filter::EnchantedByYou
                        | Filter::Equipped
                        | Filter::EquippedWith(_)
                        | Filter::Modified
                )
            }
        }
        let Condition::Is(objects, filter) = self else {
            return false;
        };
        (*objects == Objects::TriggeredOn || own && *objects == Objects::This)
            && is_attachment(filter)
    }
}
