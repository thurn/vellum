// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodmark Mentor {1}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! Red creatures you control have first strike.
// End of the generated card header.
// Phase draft 5d08694d5da4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodmarkMentor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::RED),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
