// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquility {2}{G}
//! Sorcery
//!
//! Destroy all enchantments.
// End of the generated card header.
// Provisional (unread b62213b11df6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tranquility
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
