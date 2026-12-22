// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterio's Phantasm {1}{U}
//! Creature — Illusion Villain, 1/3
//!
//! Flying, vigilance
//! Whenever this creature attacks, mill a card. (Put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Phase draft f155bf34d83d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysteriosPhantasm
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&mill(you(), 1))])
    .card();
