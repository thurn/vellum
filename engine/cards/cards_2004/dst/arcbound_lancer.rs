// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Lancer {7}
//! Artifact Creature — Beast, 0/0
//!
//! First strike
//! Modular 4 (This creature enters with four +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Phase draft 0db16bb04688: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundLancer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::modular(4), Ability::modular_dies()])
    .card();
