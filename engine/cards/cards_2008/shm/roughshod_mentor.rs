// Generated from the card store by `just card header`: notes go below the end marker.
//! Roughshod Mentor {5}{G}
//! Creature — Giant Warrior, 5/4
//!
//! Green creatures you control have trample.
// End of the generated card header.
// Phase draft 8c142857b73d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoughshodMentor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
