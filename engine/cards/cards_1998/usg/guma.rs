// Generated from the card store by `just card header`: notes go below the end marker.
//! Guma {2}{R}
//! Creature — Cat, 2/2
//!
//! Protection from blue
// End of the generated card header.
// Phase draft aebbbb93e5dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Guma
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE,
        ))],
    })])
    .card();
