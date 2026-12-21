// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarblade Scout {1}{B}
//! Creature — Elf Scout, 2/2
//!
//! Lifelink
//! When this creature enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
// End of the generated card header.
// Phase draft 4df552c50fe0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarbladeScout
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
