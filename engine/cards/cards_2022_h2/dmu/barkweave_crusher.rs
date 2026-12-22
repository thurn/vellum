// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkweave Crusher {3}{G}
//! Creature — Elemental Warrior, 2/5
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.
// Phase draft 46716c2d6c64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkweaveCrusher
    .abilities(&[Ability::enlist()])
    .card();
