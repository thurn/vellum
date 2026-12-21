// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Skullkeeper {1}{U}
//! Creature — Snake Shaman, 2/1
//!
//! When this creature enters, mill two cards.
// End of the generated card header.
// Phase draft 16f7fe4cd7b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiSkullkeeper
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
