// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkweave Crusher {3}{G}
//! Creature — Elemental Warrior, 2/5
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.
// Provisional (unread 46716c2d6c64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkweaveCrusher
    .abilities(&[Ability::enlist()])
    .card();
