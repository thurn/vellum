// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmering Barrier {1}{W}
//! Creature — Wall, 1/3
//!
//! Defender (This creature can't attack.)
//! First strike
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 3537c4392e48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmeringBarrier
    .keywords(Keywords::DEFENDER.union(Keywords::FIRST_STRIKE))
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
