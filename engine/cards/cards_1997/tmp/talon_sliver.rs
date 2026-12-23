// Generated from the card store by `just card header`: notes go below the end marker.
//! Talon Sliver {1}{W}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have first strike.
// End of the generated card header.
// Phase draft f6a5d7dd2eab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalonSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
