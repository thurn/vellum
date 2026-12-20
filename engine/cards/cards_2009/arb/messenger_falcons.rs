// Generated from the card store by `just card header`: notes go below the end marker.
//! Messenger Falcons {2}{G/U}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 8449efa13421: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MessengerFalcons
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
