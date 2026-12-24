// Generated from the card store by `just card header`: notes go below the end marker.
//! Pledge of Unity {1}{G}{W}
//! Instant
//!
//! Put a +1/+1 counter on each creature you control. You gain 1 life for each creature you control.
// End of the generated card header.
// Provisional (unread 47a360f6ef62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PledgeOfUnity
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        },
    ]))])
    .card();
