// Generated from the card store by `just card header`: notes go below the end marker.
//! Levitation {2}{U}{U}
//! Enchantment
//!
//! Creatures you control have flying.
// End of the generated card header.
// Phase draft c47b0516791c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Levitation
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
