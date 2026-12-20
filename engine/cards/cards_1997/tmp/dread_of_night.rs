// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread of Night {B}
//! Enchantment
//!
//! White creatures get -1/-1.
// End of the generated card header.
// Phase draft d1934e0f8bd9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadOfNight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
