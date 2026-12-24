// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Toad {2}{B}
//! Creature — Frog, 1/1
//!
//! When this creature dies, each opponent discards a card.
// End of the generated card header.
// Provisional (unread b68c02fc75e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousToad
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&discard(each_opponent(), 1))])
    .card();
