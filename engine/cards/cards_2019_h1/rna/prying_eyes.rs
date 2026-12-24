// Generated from the card store by `just card header`: notes go below the end marker.
//! Prying Eyes {4}{U}{U}
//! Instant
//!
//! Draw four cards, then discard two cards.
// End of the generated card header.
// Provisional (unread 0516396c255b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PryingEyes
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 4), discard(you(), 2)]))])
    .card();
