// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidings {3}{U}{U}
//! Sorcery
//!
//! Draw four cards.
// End of the generated card header.
// Provisional (unread 4165a90179d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tidings
    .abilities(&[Ability::spell().effect(&draw(you(), 4))])
    .card();
