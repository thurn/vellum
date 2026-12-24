// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Ingenuity {3}{U}{U}
//! Instant
//!
//! Draw three cards.
// End of the generated card header.
// Provisional (unread 58a5290c205e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesIngenuity
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();
