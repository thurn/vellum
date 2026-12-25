// Generated from the card store by `just card header`: notes go below the end marker.
//! Ritual of Rejuvenation {2}{W}
//! Instant
//!
//! You gain 4 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread bc69c315c76f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitualOfRejuvenation
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 4), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
