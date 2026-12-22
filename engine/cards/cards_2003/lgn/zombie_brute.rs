// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Brute {6}{B}
//! Creature — Zombie, 5/4
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in
//! your hand.)
//! Trample
// End of the generated card header.
// Phase draft 9b930c9c2c98: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieBrute
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::amplify(1)])
    .card();
