// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoreline Raider {2}{U}
//! Creature — Merfolk, 2/2
//!
//! Protection from Kavu
// End of the generated card header.
// Provisional (unread 8226d9cf2f41, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShorelineRaider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Subtype(Subtype::Kavu),
        ))],
    })])
    .card();
