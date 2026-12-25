// Generated from the card store by `just card header`: notes go below the end marker.
//! Revitalize {1}{W}
//! Instant
//!
//! You gain 3 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 65d32c4770e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Revitalize
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)]))])
    .card();
