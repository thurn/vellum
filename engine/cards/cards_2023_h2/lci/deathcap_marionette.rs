// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcap Marionette {1}{B}
//! Creature — Fungus, 1/1
//!
//! Deathtouch
//! When this creature enters, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
// End of the generated card header.
// Phase draft cb06fe3bbc20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcapMarionette
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&may(you(), &mill(you(), 2)))])
    .card();
