// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuktuk Rubblefort {2}{R}
//! Creature — Wall, 0/3
//!
//! Defender, reach
//! Creatures you control have haste.
// End of the generated card header.
// Phase draft 528be9f6cec0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuktukRubblefort
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
