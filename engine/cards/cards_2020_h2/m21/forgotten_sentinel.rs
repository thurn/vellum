// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Sentinel {4}
//! Artifact Creature — Golem, 4/3
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 8e6571299718: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenSentinel
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
