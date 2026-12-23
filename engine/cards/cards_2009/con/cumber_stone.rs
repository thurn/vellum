// Generated from the card store by `just card header`: notes go below the end marker.
//! Cumber Stone {3}{U}
//! Artifact
//!
//! Creatures your opponents control get -1/-0.
// End of the generated card header.
// Phase draft 0b0174ebb1c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CumberStone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, 0)],
    })])
    .card();
