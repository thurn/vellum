// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcap Marionette {1}{B}
//! Creature — Fungus, 1/1
//!
//! Deathtouch
//! When this creature enters, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
// End of the generated card header.
// Provisional (unread cb06fe3bbc20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcapMarionette
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&may(you(), &mill(you(), 2)))])
    .card();
