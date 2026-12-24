// Generated from the card store by `just card header`: notes go below the end marker.
//! Crooked Custodian {1}{B}
//! Creature — Ogre Rogue, 3/2
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread ebdb323c6b0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrookedCustodian
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
