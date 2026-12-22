// Generated from the card store by `just card header`: notes go below the end marker.
//! Uruk-hai Berserker {2}{B}
//! Creature — Orc Berserker, 3/2
//!
//! When this creature enters, the Ring tempts you.
// End of the generated card header.
// Phase draft 7dcc5795f1d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrukHaiBerserker
    .abilities(&[when_enters(&ring_tempts(you()))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
