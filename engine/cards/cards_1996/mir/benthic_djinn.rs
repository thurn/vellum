// Generated from the card store by `just card header`: notes go below the end marker.
//! Benthic Djinn {2}{U}{B}
//! Creature — Djinn, 5/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! At the beginning of your upkeep, you lose 2 life.
// End of the generated card header.
// Provisional (unread 14096d515d3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenthicDjinn
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
    ])
    .card();
