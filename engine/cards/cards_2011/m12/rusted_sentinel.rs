// Generated from the card store by `just card header`: notes go below the end marker.
//! Rusted Sentinel {4}
//! Artifact Creature — Golem, 3/4
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 0748d6cc71e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustedSentinel
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
