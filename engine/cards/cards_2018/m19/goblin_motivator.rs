// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Motivator {R}
//! Creature — Goblin Warrior, 1/1
//!
//! {T}: Target creature gains haste until end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread 00d81a964ccf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinMotivator
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
