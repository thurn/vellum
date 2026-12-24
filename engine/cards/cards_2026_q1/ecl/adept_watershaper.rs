// Generated from the card store by `just card header`: notes go below the end marker.
//! Adept Watershaper {2}{W}
//! Creature — Merfolk Cleric, 3/4
//!
//! Other tapped creatures you control have indestructible.
// End of the generated card header.
// Phase draft 508d8cc15475: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
