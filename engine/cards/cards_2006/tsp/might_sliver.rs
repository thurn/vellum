// Generated from the card store by `just card header`: notes go below the end marker.
//! Might Sliver {4}{G}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures get +2/+2.
// End of the generated card header.
// Phase draft 3df0b8867315: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
