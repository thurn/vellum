// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugitive Listener {2}{B}
//! Creature — El-Aurian Scout, 3/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Phase draft 889a2bbc0dee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FugitiveListener
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
