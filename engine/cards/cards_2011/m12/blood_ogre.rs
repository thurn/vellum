// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Ogre {2}{R}
//! Creature — Ogre Warrior, 2/2
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! First strike (This creature deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (unread 222552ba2480, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodOgre
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::bloodthirst(1)])
    .card();
