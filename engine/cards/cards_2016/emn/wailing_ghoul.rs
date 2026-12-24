// Generated from the card store by `just card header`: notes go below the end marker.
//! Wailing Ghoul {1}{B}
//! Creature — Zombie, 1/3
//!
//! When this creature enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread a673d94796f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WailingGhoul
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
