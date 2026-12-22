// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Outcasts {2}{B}{B}
//! Creature — Vampire, 2/2
//!
//! Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1
//! counters on it.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// End of the generated card header.
// Phase draft 40d4d1840ea6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireOutcasts
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::bloodthirst(2)])
    .card();
