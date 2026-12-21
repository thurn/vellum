// Generated from the card store by `just card header`: notes go below the end marker.
//! Knighthood {2}{W}
//! Enchantment
//!
//! Creatures you control have first strike.
// End of the generated card header.
// Phase draft 2937ad7423d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Knighthood
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
