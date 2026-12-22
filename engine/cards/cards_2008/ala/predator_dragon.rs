// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator Dragon {3}{R}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste
//! Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 24e8907369dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::devour(2)])
    .card();
