// Generated from the card store by `just card header`: notes go below the end marker.
//! Nearheath Stalker {4}{R}
//! Creature — Vampire Rogue, 4/1
//!
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread c48eb24fae59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NearheathStalker
    .abilities(&[Ability::undying()])
    .card();
