// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Prototype {1}{W}
//! Artifact Creature — Assembly-Worker, 0/0
//!
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Phase draft a5b7e884d3bc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundPrototype
    .abilities(&[Ability::modular(2), Ability::modular_dies()])
    .card();
