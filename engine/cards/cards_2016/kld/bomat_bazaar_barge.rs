// Generated from the card store by `just card header`: notes go below the end marker.
//! Bomat Bazaar Barge {4}
//! Artifact — Vehicle, 5/5
//!
//! When this Vehicle enters, draw a card.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 510451cada5d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BomatBazaarBarge
    .abilities(&[when_enters(&draw(you(), 1)), Ability::crew(3)])
    .card();
