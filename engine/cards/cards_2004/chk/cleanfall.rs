// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleanfall {2}{W}
//! Sorcery — Arcane
//!
//! Destroy all enchantments.
// End of the generated card header.
// Phase draft 80d164a6f6c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cleanfall
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
