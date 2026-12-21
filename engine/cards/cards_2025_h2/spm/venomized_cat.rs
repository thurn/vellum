// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomized Cat {2}{B}
//! Creature — Symbiote Cat Villain, 2/3
//!
//! Deathtouch
//! When this creature enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
// End of the generated card header.
// Phase draft 4e12b2ee8af0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomizedCat
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
