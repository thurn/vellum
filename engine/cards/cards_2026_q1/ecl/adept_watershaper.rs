// Generated from the card store by `just card header`: notes go below the end marker.
//! Adept Watershaper {2}{W}
//! Creature — Merfolk Cleric, 3/4
//!
//! Other tapped creatures you control have indestructible.
// End of the generated card header.
// Provisional (unread 508d8cc15475, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdeptWatershaper
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Tapped,
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
