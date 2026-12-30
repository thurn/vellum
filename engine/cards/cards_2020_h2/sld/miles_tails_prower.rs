// Generated from the card store by `just card header`: notes go below the end marker.
//! Miles "Tails" Prower {1}{W}{U}
//! Legendary Creature — Fox Artificer, 3/1
//!
//! Flash
//! Flying
//! Whenever a Vehicle you control enters, draw a card if it has flying. Otherwise, put a flying
//! counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MilesTailsPrower
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
    ))
    .effect(&if_else(
        Condition::Is(that_card(), Filter::Keywords(Keywords::FLYING)),
        &draw(you(), 1),
        &add_counters(that_card(), CounterKind::Flying, 1),
    ))])
    .card();
