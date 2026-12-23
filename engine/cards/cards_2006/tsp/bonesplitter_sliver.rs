// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonesplitter Sliver {3}{R}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures get +2/+0.
// End of the generated card header.
// Phase draft c7549970498a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonesplitterSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
