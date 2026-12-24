// Generated from the card store by `just card header`: notes go below the end marker.
//! Axgard Cavalry {1}{R}
//! Creature — Dwarf Berserker, 2/2
//!
//! {T}: Target creature gains haste until end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread b981fd507cac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxgardCavalry
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
