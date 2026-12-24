// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Thunder-Thief {3}{U}
//! Creature — Turtle Rogue, 4/4
//!
//! Flash
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 681bb7af7c8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringThunderThief
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
