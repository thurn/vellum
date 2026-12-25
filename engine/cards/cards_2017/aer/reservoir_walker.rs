// Generated from the card store by `just card header`: notes go below the end marker.
//! Reservoir Walker {5}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature enters, you gain 3 life and get {E}{E}{E} (three energy counters).
// End of the generated card header.
// Provisional (unread 098f25bf2c3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReservoirWalker
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 3),
        add_player_counters(you(), CounterKind::Energy, 3),
    ]))])
    .card();
