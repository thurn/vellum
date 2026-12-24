// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Gate {2}{B}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! Protection from black
// End of the generated card header.
// Phase draft 763a90969009: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CemeteryGate
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
