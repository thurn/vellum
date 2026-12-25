// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Outrider {3}{G}
//! Creature — Elf Warrior, 3/1
//!
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread f2874b20104e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladOutrider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ARTIFACT),
        ))],
    })])
    .card();
