// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Bodyguard {3}{G}{W}
//! Creature — Rhino Monk Soldier, 2/3
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread 615afb53f5eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxBodyguard
    .abilities(&[Ability::exalted(), when_enters(&gain_life(you(), 3))])
    .card();
