// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Safeguard {2}{G/W}
//! Creature — Centaur Warrior, 3/1
//!
//! ({G/W} can be paid with either {G} or {W}.)
//! When this creature dies, you may gain 3 life.
// End of the generated card header.
// Phase draft b7603b109619: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurSafeguard
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(you(), &gain_life(you(), 3)))])
    .card();
