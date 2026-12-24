// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Speakers {W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from black
// End of the generated card header.
// Provisional (unread 1628428a3ee4, rulings, ui): `just set debt` says what is left to settle.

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
