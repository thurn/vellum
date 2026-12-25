//! What the targets of an ability ask a game to keep.
//!
//! Implements: none. Reads card definitions for the capabilities of a game.

use vellum_card::{Ability, DealtTo, Trigger, TriggerEvent};

use super::{Capabilities, Capability};

/// What a target compared with an amount asks for ([`vellum_card::StatValue::Amount`]), and a
/// trigger on a spell's only target ([`DealtTo::SoleTarget`]).
///
/// A copy of a permanent with a target bounded by the mana spent to cast it reads what was spent
/// on the card that became the copy, which does not read it itself, so every spell records what
/// it spent.
pub(super) fn amounts(ability: &Ability) -> Capabilities {
    let modes = ability.modes().into_iter().flat_map(|modal| modal.modes);
    let mut targets = (ability.targets().iter()).chain(modes.flat_map(|mode| mode.targets));
    let mut found = Capabilities::when(
        targets.any(|spec| spec.filter.reads_amount().is_some()),
        Capability::BoundsTargets,
    );
    if ability.triggers_as_this_enters()
        && (ability.targets().iter()).any(|spec| spec.filter.reads_mana_spent())
    {
        found |= Capability::ManaSpentOnAnySpell.bit() | Capability::EntersReadingManaSpent.bit();
    }
    // "That targets only a single creature" (see CR 115.9c).
    let sole = (ability.trigger().into_iter().flat_map(Trigger::events)).any(|trigger| {
        matches!(
            trigger.event,
            TriggerEvent::DealsDamage {
                to: DealtTo::SoleTarget(_),
                ..
            }
        )
    });
    found | Capabilities::when(sole, Capability::ReadsSoleTargets)
}
