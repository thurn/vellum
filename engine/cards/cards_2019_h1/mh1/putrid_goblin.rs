// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Goblin {1}{B}
//! Creature — Zombie Goblin, 2/2
//!
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 60d0e42c2574, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutridGoblin
    .abilities(&[Ability::persist()])
    .card();
