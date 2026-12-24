// Generated from the card store by `just card header`: notes go below the end marker.
//! Quick Study {2}{U}
//! Instant
//!
//! Draw two cards.
// End of the generated card header.
// Provisional (unread b1674ee9d90c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickStudy
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
