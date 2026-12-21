// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Force {5}{W}{W}{W}
//! Creature — Elemental, 7/7
//!
//! At the beginning of each upkeep, you gain 3 life.
// End of the generated card header.
// Phase draft 2f0ae5278903: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialForce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
