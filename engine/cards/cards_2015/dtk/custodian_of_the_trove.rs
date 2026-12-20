// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodian of the Trove {3}
//! Artifact Creature — Golem, 2/5
//!
//! Defender
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 5047881050f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CustodianOfTheTrove
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
