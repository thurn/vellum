// Generated from the card store by `just card header`: notes go below the end marker.
//! Khenra Eternal {1}{B}
//! Creature — Zombie Jackal Warrior, 2/2
//!
//! Afflict 1 (Whenever this creature becomes blocked, defending player loses 1 life.)
// End of the generated card header.
// Phase draft 70e15b969e29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhenraEternal
    .abilities(&[Ability::afflict(1)])
    .card();
