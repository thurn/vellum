// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon-Style Twins {3}{R}{R}
//! Creature — Human Monk, 3/3
//!
//! Double strike
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft b029118ee37d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonStyleTwins
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::prowess()])
    .card();
