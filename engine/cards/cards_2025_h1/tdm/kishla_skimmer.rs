// Generated from the card store by `just card header`: notes go below the end marker.
//! Kishla Skimmer {G}{U}
//! Creature — Bird Scout, 2/2
//!
//! Flying
//! Whenever a card leaves your graveyard during your turn, draw a card. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KishlaSkimmer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::leaves_graveyard(Players::You, Filter::Any))
            .only_if(&Condition::TurnOf(Players::You))
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .card();
