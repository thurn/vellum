// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Sliver {5}{R}
//! Creature — Sliver, 4/4
//!
//! All Sliver creatures have trample.
// End of the generated card header.
// Phase draft f0ab0287a798: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteringSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
