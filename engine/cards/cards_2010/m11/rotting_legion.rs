// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Legion {4}{B}
//! Creature — Zombie, 4/5
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread b02c4753c10e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottingLegion
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
