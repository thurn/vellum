// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakandan Drone Flock {3}{W}
//! Artifact Creature — Robot, 3/3
//!
//! Flying
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 00dc28a958db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakandanDroneFlock
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
