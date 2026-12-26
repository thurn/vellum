// Generated from the card store by `just card header`: notes go below the end marker.
//! Phylactery Lich {B}{B}{B}
//! Creature — Zombie, 5/5
//!
//! Indestructible
//! As this creature enters, put a phylactery counter on an artifact you control.
//! When you control no permanents with phylactery counters on them, sacrifice this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_PHYLACTERY: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::WithCounter(Some(CounterKind::Phylactery)),
        yours(),
    ]))),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::PhylacteryLich
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::replacing(&Replacement::put_counter_as_enters(
            &Filter::Types(Types::ARTIFACT),
            CounterKind::Phylactery,
        )),
        Ability::triggered(&Trigger::state(&NO_PHYLACTERY)).effect(&sacrifice(this())),
    ])
    .card();
