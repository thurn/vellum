// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of Brilliance {3}{U}
//! Sorcery
//!
//! Draw two cards.
// End of the generated card header.
// Provisional (unread f54bd367ca5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchOfBrilliance
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
