// Generated from the card store by `just card header`: notes go below the end marker.
//! Reviving Dose {2}{W}
//! Instant
//!
//! You gain 3 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e4433eb40a4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevivingDose
    .abilities(&[Ability::spell().effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
