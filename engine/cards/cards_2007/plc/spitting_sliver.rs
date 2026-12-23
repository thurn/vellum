// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Sliver {4}{B}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have first strike.
// End of the generated card header.
// Phase draft 8e68e2923e86: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
