//! What the targets of an ability, and a trigger on excess damage, ask a game to keep.
//!
//! Implements: none. Reads card definitions for the capabilities of a game.

use vellum_card::{Ability, DealtTo, TargetKind, Trigger, TriggerEvent};

use super::{Capabilities, Capability};

/// What a target compared with an amount asks for ([`vellum_card::StatValue::Amount`]), one that
/// may be a player who was dealt damage ([`TargetKind::DamagedPermanentOrPlayer`]), and a
/// trigger on a spell's only target ([`DealtTo::SoleTarget`]).
///
/// A copy of a permanent with a target bounded by the mana spent to cast it reads what was spent
/// on the card that became the copy, which does not read it itself, so every spell records what
/// it spent.
pub(super) fn amounts(ability: &Ability) -> Capabilities {
    let modes = ability.modes().into_iter().flat_map(|modal| modal.modes);
    let mut found = Capabilities::NONE;
    for spec in (ability.targets().iter()).chain(modes.flat_map(|mode| mode.targets)) {
        if spec.filter.reads_amount().is_some() {
            found |= Capability::BoundsTargets.bit();
        }
        // Which players were dealt damage this turn.
        if spec.kind == TargetKind::DamagedPermanentOrPlayer {
            found |= Capability::DealtDamageThisTurn.bit();
        }
    }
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

/// What an ability that triggers on excess combat damage or on damage being prevented needs.
pub(super) fn excess(ability: &Ability) -> Capabilities {
    let hears = |wanted: fn(&TriggerEvent) -> bool| {
        (ability.trigger()).is_some_and(|trigger| trigger.events().any(|each| wanted(&each.event)))
    };
    let in_combat = hears(|event| matches!(event, TriggerEvent::DealtExcessDamage));
    let prevented = hears(|event| matches!(event, TriggerEvent::DamagePreventedTo(_)));
    Capabilities::when(in_combat, Capability::ExcessInCombat)
        | Capabilities::when(prevented, Capability::DamagePrevented)
}
