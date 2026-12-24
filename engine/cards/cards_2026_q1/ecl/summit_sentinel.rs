// Generated from the card store by `just card header`: notes go below the end marker.
//! Summit Sentinel {1}{U}
//! Creature — Elemental Soldier, 1/3
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 1314c22f23a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummitSentinel
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
