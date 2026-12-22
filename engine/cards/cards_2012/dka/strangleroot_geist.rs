// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangleroot Geist {G}{G}
//! Creature — Spirit, 2/1
//!
//! Haste
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 624f94b390fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StranglerootGeist
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::undying()])
    .card();
