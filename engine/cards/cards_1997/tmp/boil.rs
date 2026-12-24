// Generated from the card store by `just card header`: notes go below the end marker.
//! Boil {3}{R}
//! Instant
//!
//! Destroy all Islands.
// End of the generated card header.
// Provisional (unread e3a64206d258, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boil
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Island))))])
    .card();
