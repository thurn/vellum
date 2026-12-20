// Generated from the card store by `just card header`: notes go below the end marker.
//! Bad Moon {1}{B}
//! Enchantment
//!
//! Black creatures get +1/+1.
// End of the generated card header.
// Phase draft b9877823c3ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BadMoon
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
