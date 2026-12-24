// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtflare {3}{U}{R}
//! Instant
//!
//! Draw four cards, then discard two cards.
// End of the generated card header.
// Provisional (unread 1a634f8247bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtflare
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 4), discard(you(), 2)]))])
    .card();
