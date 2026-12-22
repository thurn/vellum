// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Faithbonder {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! Vigilance
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.
// Phase draft c9d6810a0714: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishFaithbonder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::enlist()])
    .card();
