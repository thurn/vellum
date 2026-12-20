// Generated from the card store by `just card header`: notes go below the end marker.
//! Crusade {W}{W}
//! Enchantment
//!
//! White creatures get +1/+1.
// End of the generated card header.
// Phase draft 85b39fc4e6e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crusade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
