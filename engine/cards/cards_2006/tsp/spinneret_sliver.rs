// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinneret Sliver {1}{G}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures have reach.
// End of the generated card header.
// Phase draft 35079bf4daf0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinneretSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::REACH)],
    })])
    .card();
