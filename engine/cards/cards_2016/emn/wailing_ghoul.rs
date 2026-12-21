// Generated from the card store by `just card header`: notes go below the end marker.
//! Wailing Ghoul {1}{B}
//! Creature — Zombie, 1/3
//!
//! When this creature enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
// End of the generated card header.
// Phase draft a673d94796f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WailingGhoul
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
