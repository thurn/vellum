// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterio's Phantasm {1}{U}
//! Creature — Illusion Villain, 1/3
//!
//! Flying, vigilance
//! Whenever this creature attacks, mill a card. (Put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread f155bf34d83d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysteriosPhantasm
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&mill(you(), 1))])
    .card();
