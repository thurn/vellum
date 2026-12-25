// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Field {2}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: This land deals 1 damage to any target."
// End of the generated card header.
// Provisional (unread 507c526b193f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedField
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
