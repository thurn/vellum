// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Ghoul {1}{B}
//! Creature — Zombie, 2/3
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 8152c3fb3a29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingGhoul
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
