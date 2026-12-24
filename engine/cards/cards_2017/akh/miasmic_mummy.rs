// Generated from the card store by `just card header`: notes go below the end marker.
//! Miasmic Mummy {1}{B}
//! Creature — Zombie Jackal, 2/2
//!
//! When this creature enters, each player discards a card.
// End of the generated card header.
// Phase draft 85df6d93e35e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiasmicMummy
    .abilities(&[when_enters(&discard(each_player(), 1))])
    .card();
