// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Burglar {1}{B}
//! Creature — Vampire Rogue, 2/2
//!
//! During your turn, this creature has lifelink.(Damage dealt by this creature also causes you to
//! gain that much life.)
// End of the generated card header.
// Provisional (unread 29298eb0f24b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodBurglar
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
