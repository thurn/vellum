// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquility {2}{G}
//! Sorcery
//!
//! Destroy all enchantments.
// End of the generated card header.
// Phase draft b62213b11df6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tranquility
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
