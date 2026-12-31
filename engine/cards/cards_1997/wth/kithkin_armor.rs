// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Armor {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked by creatures with power 3 or greater.
//! Sacrifice this Aura: The next time a source of your choice would deal damage to enchanted
//! creature this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&power_at_least(3)),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&prevent_damage(
            Recipients::Permanents(Objects::AttachedTo),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        )),
    ])
    .card();
