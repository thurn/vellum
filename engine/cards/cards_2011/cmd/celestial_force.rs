// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Force {5}{W}{W}{W}
//! Creature — Elemental, 7/7
//!
//! At the beginning of each upkeep, you gain 3 life.
// End of the generated card header.
// Provisional (unread 2f0ae5278903, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialForce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
