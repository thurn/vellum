// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Fleet Commodore {3}{R}
//! Creature — Ogre Pirate, 5/2
//!
//! Trample
//! When this creature enters, you become the monarch.
// End of the generated card header.
// Provisional (unread 8eb2ad79ccba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonFleetCommodore
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&become_monarch(you()))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
