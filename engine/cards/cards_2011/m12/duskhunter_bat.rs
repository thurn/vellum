// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskhunter Bat {1}{B}
//! Creature — Bat, 1/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Flying
// End of the generated card header.
// Provisional (unread 7b9d0b1e89b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskhunterBat
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::bloodthirst(1)])
    .card();
