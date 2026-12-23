// Generated from the card store by `just card header`: notes go below the end marker.
//! Fury Sliver {5}{R}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have double strike.
// End of the generated card header.
// Phase draft 5ba224d5b7a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurySliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
