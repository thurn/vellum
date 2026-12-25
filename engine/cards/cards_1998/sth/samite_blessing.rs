// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Blessing {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: The next time a source of your choice would deal damage to target
//! creature this turn, prevent that damage."
// End of the generated card header.
// Provisional (unread 5cbcba6fa112, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiteBlessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        ))])
    .card();
