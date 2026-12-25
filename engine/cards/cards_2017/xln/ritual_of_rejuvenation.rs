// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Rejuvenation {2}{W}
//! Instant
//!
//! You gain 4 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 18d64f8b6c02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfRejuvenation
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[gain_life(you(), 4), draw(you(), 1)]))])
    .card();
