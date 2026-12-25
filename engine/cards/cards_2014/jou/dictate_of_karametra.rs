// Generated from the card store by `just card header`: notes go below the end marker.
//! Dictate of Karametra {3}{G}{G}
//! Enchantment
//!
//! Flash
//! Whenever a player taps a land for mana, that player adds one mana of any type that land
//! produced.
// End of the generated card header.
// Provisional (unread c68d3b80235e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DictateOfKarametra
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(land()),
        Added::TypeProduced,
    ))])
    .card();
