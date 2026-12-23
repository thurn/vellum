// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Sliver {1}{U}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have flying.
// End of the generated card header.
// Phase draft 24ca5919d60c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
