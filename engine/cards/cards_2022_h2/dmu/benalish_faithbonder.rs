// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Faithbonder {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! Vigilance
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
// End of the generated card header.
// Provisional (unread c9d6810a0714, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishFaithbonder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::enlist()])
    .card();
