// Generated from the card store by `just card header`: notes go below the end marker.
//! Mausoleum Harpy {4}{B}
//! Creature — Harpy, 3/3
//!
//! Flying
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Whenever another creature you control dies, if you have the city's blessing, put a +1/+1 counter
//! on this creature.
// End of the generated card header.
// Provisional (unread cf9d8f1525e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MausoleumHarpy
    .keywords(Keywords::ASCEND.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .only_if(&Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
