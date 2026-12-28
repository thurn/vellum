//! What an ability may ask of the loyalty ability whose activation it triggered on.
//!
//! Implements: none. `vellum_rules` notes the counters removed as the ability triggers.

use super::{Checked, Malformed};
use crate::ability::Ability;
use crate::trigger::{Act, Acts, TriggerEvent};

/// "If you removed two or more loyalty counters to activate it"
/// ([`crate::Condition::RemovedLoyaltyAtLeast`]) is about the activation of a loyalty ability: it is
/// the whole intervening "if" of an ability that triggers on nothing else.
pub(super) const fn removed(ability: &Ability) -> Checked {
    if let Some(trigger) = ability.trigger()
        && let TriggerEvent::Acts(acts) = trigger.event
        && acts.within(Acts::of(Act::ActivatesLoyalty))
        && trigger.alternative.is_none()
        && let Some(condition) = ability.condition()
        && condition.asks_removed_loyalty()
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::RemovedLoyaltyAtLeast anywhere but as the whole `only_if` of a trigger on activating a loyalty ability",
        ))
    }
}
