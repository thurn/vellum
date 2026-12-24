// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Drillmaster {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {T}: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 34f6e2506663, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiDrillmaster
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
