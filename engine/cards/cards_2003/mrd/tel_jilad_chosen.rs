// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Chosen {1}{G}
//! Creature — Elf Warrior, 2/1
//!
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread 460767487a80, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladChosen
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Artifacts,
        ))],
    })])
    .card();
