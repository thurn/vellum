// Generated from the card store by `just card header`: notes go below the end marker.
//! Groundshaker Sliver {6}{G}
//! Creature — Sliver, 5/5
//!
//! Sliver creatures you control have trample. (A creature with trample can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft 3147d98a9205: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GroundshakerSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
