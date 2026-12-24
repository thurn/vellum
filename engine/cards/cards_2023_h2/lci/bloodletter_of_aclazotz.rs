// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodletter of Aclazotz {1}{B}{B}{B}
//! Creature — Vampire Demon, 2/4
//!
//! Flying
//! If an opponent would lose life during your turn, they lose twice that much life instead. (Damage
//! causes loss of life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodletterOfAclazotz
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::multiplies_life_lost(Players::EachOpponent, 2))
            .only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
