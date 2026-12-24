// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon-Style Twins {3}{R}{R}
//! Creature — Human Monk, 3/3
//!
//! Double strike
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread b029118ee37d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonStyleTwins
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::prowess()])
    .card();
