// Generated from the card store by `just card header`: notes go below the end marker.
//! Rusted Sentinel {4}
//! Artifact Creature — Golem, 3/4
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 0748d6cc71e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustedSentinel
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
