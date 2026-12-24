// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Speakers {W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from black
// End of the generated card header.
// Phase draft 1628428a3ee4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathSpeakers
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
