// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodian of the Trove {3}
//! Artifact Creature — Golem, 2/5
//!
//! Defender
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 5047881050f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CustodianOfTheTrove
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
