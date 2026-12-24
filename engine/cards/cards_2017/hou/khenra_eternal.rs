// Generated from the card store by `just card header`: notes go below the end marker.
//! Khenra Eternal {1}{B}
//! Creature — Zombie Jackal Warrior, 2/2
//!
//! Afflict 1 (Whenever this creature becomes blocked, defending player loses 1 life.)
// End of the generated card header.
// Provisional (unread 70e15b969e29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhenraEternal
    .abilities(&[Ability::afflict(1)])
    .card();
