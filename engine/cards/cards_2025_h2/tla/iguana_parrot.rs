// Generated from the card store by `just card header`: notes go below the end marker.
//! Iguana Parrot {2}{U}
//! Creature — Lizard Bird Pirate, 2/2
//!
//! Flying, vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread e04b4b2d2918, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IguanaParrot
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::prowess()])
    .card();
