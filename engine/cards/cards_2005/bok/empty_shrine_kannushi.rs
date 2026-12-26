// Generated from the card store by `just card header`: notes go below the end marker.
//! Empty-Shrine Kannushi {W}
//! Creature — Human Cleric, 1/1
//!
//! This creature has protection from each color among permanents you control.
// End of the generated card header.
// Provisional (unread 42bab1ffeaee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmptyShrineKannushi
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddProtection(Protection::ColorsOf(
            &permanents(Filter::Whose(&Players::You)),
        ))],
    })])
    .card();
