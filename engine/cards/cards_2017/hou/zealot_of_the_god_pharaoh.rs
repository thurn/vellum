// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealot of the God-Pharaoh {3}{R}
//! Creature — Minotaur Archer, 4/3
//!
//! {4}{R}: This creature deals 2 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread 30ba7274ad15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealotOfTheGodPharaoh
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{R}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2))])
    .card();
