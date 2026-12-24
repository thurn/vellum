// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Regisaur {2}{B}
//! Creature — Zombie Dinosaur, 7/6
//!
//! At the beginning of your upkeep, discard a card.
// End of the generated card header.
// Provisional (unread 10b993301fd8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottingRegisaur
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&discard(you(), 1)),
    ])
    .card();
