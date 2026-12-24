// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Brute {6}{B}
//! Creature — Zombie, 5/4
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in
//! your hand.)
//! Trample
// End of the generated card header.
// Provisional (unread 9b930c9c2c98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieBrute
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::amplify(1)])
    .card();
