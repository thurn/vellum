// Generated from the card store by `just card header`: notes go below the end marker.
//! Resupply {5}{W}
//! Instant
//!
//! You gain 6 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread bd4c78beb5b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Resupply
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 6), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
