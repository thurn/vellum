// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Contempt {3}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, put a rejection counter on each creature your opponents control.
//! At the beginning of your end step, for each opponent, choose up to one target creature they
//! control with a rejection counter on it. That creature's owner puts it on their choice of the top
//! or bottom of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianContempt
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            CounterKind::Rejection,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::Rejection),
                ]))
                .for_each_opponent(),
            )
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
    ])
    .card();
