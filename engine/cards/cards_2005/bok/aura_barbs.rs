// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Barbs {2}{R}
//! Instant — Arcane
//!
//! Each enchantment deals 2 damage to its controller, then each Aura attached to a creature deals 2
//! damage to the creature it's attached to.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Aura attached to a creature."
const AURAS_ON_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
]));

pub static CARD: CardDef = Printed::AuraBarbs
    .abilities(&[Ability::spell().effect(&sequence(&[
        damage_by_each(
            permanents(Filter::Types(Types::ENCHANTMENT)),
            OwnRecipient::Controller,
            2,
        ),
        damage_by_each(AURAS_ON_CREATURES, OwnRecipient::Host, 2),
    ]))])
    .card();
