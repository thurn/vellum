// Generated from the card store by `just card header`: notes go below the end marker.
//! Winding Wurm {4}{G}
//! Creature — Wurm, 6/6
//!
//! Echo {4}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 041b6156029e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindingWurm
    .abilities(&[Ability::echo(mana("{4}{G}"))])
    .card();
