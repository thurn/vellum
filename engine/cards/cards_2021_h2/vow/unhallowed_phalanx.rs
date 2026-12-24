// Generated from the card store by `just card header`: notes go below the end marker.
//! Unhallowed Phalanx {4}{B}
//! Creature — Zombie Soldier, 1/13
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 0a6d78c35bf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnhallowedPhalanx
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
