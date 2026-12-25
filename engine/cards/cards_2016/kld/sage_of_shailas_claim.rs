// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Shaila's Claim {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
// End of the generated card header.
// Provisional (unread cba35ec32c55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfShailasClaim
    .abilities(&[when_enters(&add_player_counters(
        you(),
        CounterKind::Energy,
        3,
    ))])
    .card();
