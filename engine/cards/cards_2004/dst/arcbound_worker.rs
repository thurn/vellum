// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Worker {1}
//! Artifact Creature — Construct, 0/0
//!
//! Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1
//! counters on target artifact creature.)
// End of the generated card header.
// Phase draft 472f2f3ce230: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundWorker
    .abilities(&[Ability::modular(1), Ability::modular_dies()])
    .card();
