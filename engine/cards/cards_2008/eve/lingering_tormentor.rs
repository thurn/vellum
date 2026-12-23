// Generated from the card store by `just card header`: notes go below the end marker.
//! Lingering Tormentor {3}{B}
//! Creature — Spirit, 2/2
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft dac4d3265e17: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LingeringTormentor
    .keywords(Keywords::FEAR)
    .abilities(&[Ability::persist()])
    .card();
