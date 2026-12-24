// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Protector {10}{G}
//! Creature — Avatar, 10/10
//!
//! This spell costs {1} less to cast for each creature your opponents control.
//! When this creature enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread fd9c015491be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalProtector
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))),
        ))
        .on_the_stack(),
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
