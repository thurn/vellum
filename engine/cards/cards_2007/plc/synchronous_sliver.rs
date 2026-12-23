// Generated from the card store by `just card header`: notes go below the end marker.
//! Synchronous Sliver {4}{U}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have vigilance.
// End of the generated card header.
// Phase draft 0832a3646b39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynchronousSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
