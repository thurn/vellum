// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Rampart {2}{R}
//! Creature — Wall, 1/3
//!
//! Defender
//! {T}: Target creature gains haste until end of turn.
// End of the generated card header.
// Phase draft 737f582b1998: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleRampart
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
