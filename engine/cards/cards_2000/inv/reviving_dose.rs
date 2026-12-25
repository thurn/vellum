// Generated from the card store by `just card header`: notes go below the end marker.
//! Reviving Dose {2}{W}
//! Instant
//!
//! You gain 3 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 9f3a6b94feda, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevivingDose
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)]))])
    .card();
