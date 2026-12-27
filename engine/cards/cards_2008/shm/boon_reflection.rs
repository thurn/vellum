// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon Reflection {4}{W}
//! Enchantment
//!
//! If you would gain life, you gain twice that much life instead.
// End of the generated card header.
// Provisional (unread c5aa7d730211, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonReflection
    .abilities(&[Ability::replacing(&Replacement::multiplies_life_gained(
        Players::You,
        2,
    ))])
    .card();
