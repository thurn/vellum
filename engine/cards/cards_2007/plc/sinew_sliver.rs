// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinew Sliver {1}{W}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures get +1/+1.
// End of the generated card header.
// Phase draft 0ec70853aa6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinewSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
