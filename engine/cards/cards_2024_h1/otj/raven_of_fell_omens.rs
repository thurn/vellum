// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven of Fell Omens {1}{B}
//! Creature — Bird, 1/2
//!
//! Flying
//! Whenever you commit a crime, each opponent loses 1 life and you gain 1 life. This ability
//! triggers only once each turn. (Targeting opponents, anything they control, and/or cards in their
//! graveyards is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenOfFellOmens
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
