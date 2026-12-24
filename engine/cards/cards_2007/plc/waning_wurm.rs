// Generated from the card store by `just card header`: notes go below the end marker.
//! Waning Wurm {3}{B}
//! Creature — Zombie Wurm, 7/6
//!
//! Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep,
//! remove a time counter from it. When the last is removed, sacrifice it.)
// End of the generated card header.
// Provisional (unread 88e6fe141bb6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaningWurm
    .abilities(&[
        Ability::vanishing(2),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
    ])
    .card();
