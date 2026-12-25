// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Trooper {1}{R}{R}{W}
//! Creature — Elemental Soldier, 6/1
//!
//! Trample, lifelink, haste
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 70236d7abb5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkTrooper
    .keywords(
        Keywords::HASTE
            .union(Keywords::LIFELINK)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
