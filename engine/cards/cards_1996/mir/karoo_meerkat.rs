// Generated from the card store by `just card header`: notes go below the end marker.
//! Karoo Meerkat {1}{G}
//! Creature — Mongoose, 2/1
//!
//! Protection from blue
// End of the generated card header.
// Phase draft 7bae125bdea6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarooMeerkat
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE,
        ))],
    })])
    .card();
