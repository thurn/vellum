// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Iteration {U}{R}
//! Instant
//!
//! When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new
//! targets for the copy.
//! Flashback {1}{U}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicIteration
    .abilities(&[
        Ability::spell().effect(&delay(1)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}{R}"),
        parts: &[],
    }])
    .card();
