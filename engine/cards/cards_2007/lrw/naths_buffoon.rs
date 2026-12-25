// Generated from the card store by `just card header`: notes go below the end marker.
//! Nath's Buffoon {1}{B}
//! Creature — Goblin Rogue, 1/1
//!
//! Protection from Elves
// End of the generated card header.
// Provisional (unread b4876fc4799a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NathsBuffoon
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Subtype(Subtype::Elf),
        ))],
    })])
    .card();
