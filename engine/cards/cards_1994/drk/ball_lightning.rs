// Generated from the card store by `just card header`: notes go below the end marker.
//! Ball Lightning {R}{R}{R}
//! Creature — Elemental, 6/1
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallLightning
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
