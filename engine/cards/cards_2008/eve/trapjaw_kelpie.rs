// Generated from the card store by `just card header`: notes go below the end marker.
//! Trapjaw Kelpie {4}{G/U}{G/U}
//! Creature — Beast, 3/3
//!
//! Flash
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread ef2ba4901eec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapjawKelpie
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::persist()])
    .card();
