// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Outcasts {2}{B}{B}
//! Creature — Vampire, 2/2
//!
//! Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1
//! counters on it.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// End of the generated card header.
// Provisional (unread 40d4d1840ea6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireOutcasts
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::bloodthirst(2)])
    .card();
