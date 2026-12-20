// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Behemoth {5}{G}
//! Creature — Elemental, 5/4
//!
//! Trample
//! Multicolored creatures you control have trample.
// End of the generated card header.
// Phase draft 1b24dad30298: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeBehemoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
