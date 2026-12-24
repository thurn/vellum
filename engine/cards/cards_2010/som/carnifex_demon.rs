// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnifex Demon {4}{B}{B}
//! Creature — Phyrexian Demon, 6/6
//!
//! Flying
//! This creature enters with two -1/-1 counters on it.
//! {B}, Remove a -1/-1 counter from this creature: Put a -1/-1 counter on each other creature.
// End of the generated card header.
// Phase draft d35e1c5d5629: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnifexDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::remove(CounterKind::MinusOne)],
        ))
        .effect(&add_counters(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();
