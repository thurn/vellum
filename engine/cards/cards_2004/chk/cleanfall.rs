// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleanfall {2}{W}
//! Sorcery — Arcane
//!
//! Destroy all enchantments.
// End of the generated card header.
// Provisional (unread 80d164a6f6c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cleanfall
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
