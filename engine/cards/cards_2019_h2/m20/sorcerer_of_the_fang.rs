// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerer of the Fang {1}{B}
//! Creature — Human Wizard Sorcerer, 1/3
//!
//! {5}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread 4fa756fde790, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcererOfTheFang
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
