// Generated from the card store by `just card header`: notes go below the end marker.
//! Palace Sentinels {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! When this creature enters, you become the monarch.
// End of the generated card header.
// Provisional (unread 86b56f645241, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalaceSentinels
    .abilities(&[when_enters(&become_monarch(you()))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
