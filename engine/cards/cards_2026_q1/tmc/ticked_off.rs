// Generated from the card store by `just card header`: notes go below the end marker.
//! Ticked Off {1}{R}
//! Sorcery
//!
//! Target creature gains double strike until end of turn. (It deals both first-strike and regular
//! combat damage.)
// End of the generated card header.
// Phase draft ff4a1df4f9e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TickedOff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
