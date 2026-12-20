// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrosive Mentor {2}{B}
//! Creature — Elemental Rogue, 1/3
//!
//! Black creatures you control have wither. (They deal damage to creatures in the form of -1/-1
//! counters.)
// End of the generated card header.
// Phase draft ee7b6ba93c5f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorrosiveMentor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::BLACK),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::WITHER)],
    })])
    .card();
