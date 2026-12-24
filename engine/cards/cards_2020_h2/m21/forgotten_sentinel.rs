// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Sentinel {4}
//! Artifact Creature — Golem, 4/3
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 8e6571299718, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenSentinel
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
