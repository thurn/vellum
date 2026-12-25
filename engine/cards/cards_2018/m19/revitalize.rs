// Generated from the card store by `just card header`: notes go below the end marker.
//! Revitalize {1}{W}
//! Instant
//!
//! You gain 3 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 0296cf5ebac9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Revitalize
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
