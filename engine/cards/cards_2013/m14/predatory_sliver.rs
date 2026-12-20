// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Sliver {1}{G}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control get +1/+1.
// End of the generated card header.
// Phase draft c4a04b6d63af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorySliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
