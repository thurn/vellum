// Generated from the card store by `just card header`: notes go below the end marker.
//! Messenger Falcons {2}{G/U}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 8449efa13421, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MessengerFalcons
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
