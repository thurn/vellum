// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorger Wurm {3}{R}{G}
//! Creature — Wurm, 5/5
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
// End of the generated card header.
// Phase draft ee9fcbbf87b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgerWurm.abilities(&[Ability::devour(1)]).card();
