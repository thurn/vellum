// Generated from the card store by `just card header`: notes go below the end marker.
//! Drooling Ogre {1}{R}
//! Creature — Ogre, 3/3
//!
//! Whenever a player casts an artifact spell, that player gains control of this creature. (This
//! effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DroolingOgre
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&modify(
        this(),
        &[Modification::ControlBy(&Players::ControllerOf(
            Objects::TriggeredOn,
        ))],
        Duration::Indefinite,
    ))])
    .card();
