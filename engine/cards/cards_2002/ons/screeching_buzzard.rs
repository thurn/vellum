// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Buzzard {3}{B}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature dies, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 467f48a85151, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingBuzzard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&discard(each_opponent(), 1))])
    .card();
