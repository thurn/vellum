// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudshredder Sliver {R}{W}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control have flying and haste.
// End of the generated card header.
// Phase draft a18d07351e93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudshredderSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(
            Keywords::FLYING.union(Keywords::HASTE),
        )],
    })])
    .card();
