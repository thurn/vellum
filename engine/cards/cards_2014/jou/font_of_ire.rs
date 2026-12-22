// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Ire {1}{R}
//! Enchantment
//!
//! {3}{R}, Sacrifice this enchantment: It deals 5 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft 4bcfd1b744da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
