// Generated from the card store by `just card header`: notes go below the end marker.
//! Resupply {5}{W}
//! Instant
//!
//! You gain 6 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread fb77b576cebd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Resupply
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[gain_life(you(), 6), draw(you(), 1)]))])
    .card();
