// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel's Mercy {2}{W}{W}
//! Instant
//!
//! You gain 7 life.
// End of the generated card header.
// Provisional (unread bce93cb65123, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelsMercy
    .abilities(&[Ability::spell().effect(&gain_life(you(), 7))])
    .card();
