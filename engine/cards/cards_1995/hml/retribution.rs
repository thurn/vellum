// Generated from the card store by `just card header`: notes go below the end marker.
//! Retribution {2}{R}{R}
//! Sorcery
//!
//! Choose two target creatures controlled by the same opponent. That player chooses and sacrifices
//! one of those creatures. Put a -1/-1 counter on the other.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&target(), &nth_target(1));

pub static CARD: CardDef = Printed::Retribution
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            TargetSpec::creature().controlled_by_target(0),
        ])
        .effect(&sequence(&[
            sacrifice_chosen(Players::ControllerOf(BOTH), Filter::OneOf(&BOTH), 1),
            add_counters(except_those(&BOTH), CounterKind::MinusOne, 1),
        ]))])
    .card();
