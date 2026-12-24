// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Outrider {3}{G}
//! Creature — Elf Warrior, 3/1
//!
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread 8af4547f244a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladOutrider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Artifacts,
        ))],
    })])
    .card();
