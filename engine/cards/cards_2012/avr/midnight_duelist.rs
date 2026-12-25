// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Duelist {W}
//! Creature — Human Soldier, 1/2
//!
//! Protection from Vampires
// End of the generated card header.
// Provisional (unread c9084cece801, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightDuelist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Subtype(Subtype::Vampire),
        ))],
    })])
    .card();
