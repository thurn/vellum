// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse Tracker {B}
//! Creature — Vampire Rogue, 1/1
//!
//! Whenever this creature attacks, each opponent loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseTracker
    .abilities(&[whenever_attacks(&lose_life(each_opponent(), 1))])
    .card();
