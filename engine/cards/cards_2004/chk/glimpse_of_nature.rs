// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse of Nature {G}
//! Sorcery
//!
//! Whenever you cast a creature spell this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseOfNature
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(&Trigger::casts(Players::You, creature()).until(Duration::EndOfTurn))
            .effect(&draw(you(), 1)),
    ])
    .card();
