// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushwood Elemental {G}{G}{G}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Trample
//! At the beginning of your upkeep, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread d56c51d5bdfe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushwoodElemental
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
    ])
    .card();
