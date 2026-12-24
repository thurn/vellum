// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest of Light {2}{W}
//! Instant
//!
//! Destroy all enchantments.
// End of the generated card header.
// Provisional (unread e9e99153c3ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestOfLight
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
