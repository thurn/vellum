// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Serpent {5}{U}{U}
//! Creature — Serpent, 7/7
//!
//! At the beginning of your upkeep, mill seven cards.
// End of the generated card header.
// Provisional (unread f824ac9b5edc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianSerpent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&mill(you(), 7)),
    ])
    .card();
