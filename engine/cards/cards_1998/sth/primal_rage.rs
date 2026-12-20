// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Rage {1}{G}
//! Enchantment
//!
//! Creatures you control have trample. (A creature with trample can deal excess combat damage to
//! the player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft b35fd01bbe33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalRage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
