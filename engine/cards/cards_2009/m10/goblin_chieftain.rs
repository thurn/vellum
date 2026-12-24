// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Chieftain {1}{R}{R}
//! Creature — Goblin, 2/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Other Goblin creatures you control get +1/+1 and have haste.
// End of the generated card header.
// Phase draft 2e524049dfbb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinChieftain
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Goblin),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
