// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorger Wurm {3}{R}{G}
//! Creature — Wurm, 5/5
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgerWurm
    .abilities(&[Ability::devour(1)])
    .card();
