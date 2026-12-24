// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana's Emissary {1}{W}{B}
//! Creature — Vampire Cleric Ally, 2/2
//!
//! Flying
//! At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread d9dbeb00f92a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DranasEmissary
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
