// Generated from the card store by `just card header`: notes go below the end marker.
//! Striking Sliver {R}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control have first strike. (They deal combat damage before creatures
//! without first strike.)
// End of the generated card header.
// Phase draft 3a6fdbf13d56: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrikingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
