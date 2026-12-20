// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Reflection {4}{R}{R}
//! Enchantment
//!
//! Creatures you control have double strike.
// End of the generated card header.
// Phase draft b0f394919686: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageReflection
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
