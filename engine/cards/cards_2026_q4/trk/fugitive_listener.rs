// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugitive Listener {2}{B}
//! Creature — El-Aurian Scout, 3/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 889a2bbc0dee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FugitiveListener
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
