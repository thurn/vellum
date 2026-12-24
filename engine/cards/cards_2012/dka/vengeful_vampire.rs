// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Vampire {4}{B}{B}
//! Creature — Vampire, 3/2
//!
//! Flying
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 52d8950b6718, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulVampire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::undying()])
    .card();
