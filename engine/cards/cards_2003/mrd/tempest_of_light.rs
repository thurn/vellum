// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest of Light {2}{W}
//! Instant
//!
//! Destroy all enchantments.
// End of the generated card header.
// Phase draft e9e99153c3ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestOfLight
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
