// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Sentinel {5}{W}
//! Creature — Elemental, 3/6
//!
//! Vigilance
//! Multicolored creatures you control have vigilance.
// End of the generated card header.
// Phase draft 988f0a424b54: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeSentinel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
