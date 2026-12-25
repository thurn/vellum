// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Elemental {R}
//! Creature — Elemental, 3/1
//!
//! Trample, haste (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking. This creature can attack and {T} as soon as it comes under your control.)
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 304dbc48bfc1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkElemental
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
