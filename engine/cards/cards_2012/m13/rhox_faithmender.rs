// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Faithmender {3}{W}
//! Creature — Rhino Monk, 1/5
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! If you would gain life, you gain twice that much life instead.
// End of the generated card header.
// Provisional (unread 4137a3ae543b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxFaithmender
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::replacing(&Replacement::multiplies_life_gained(
        Players::You,
        2,
    ))])
    .card();
