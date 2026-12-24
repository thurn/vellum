// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Ire {1}{R}
//! Enchantment
//!
//! {3}{R}, Sacrifice this enchantment: It deals 5 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 4bcfd1b744da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfIre
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(5)),
    ])
    .card();
