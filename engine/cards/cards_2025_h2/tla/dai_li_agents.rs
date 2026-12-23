// Generated from the card store by `just card header`: notes go below the end marker.
//! Dai Li Agents {3}{B}{G}
//! Creature — Human Soldier, 3/4
//!
//! When this creature enters, earthbend 1, then earthbend 1. (To earthbend 1, target land you
//! control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When
//! it dies or is exiled, return it to the battlefield tapped.)
//! Whenever this creature attacks, each opponent loses X life and you gain X life, where X is the
//! number of creatures you control with +1/+1 counters on them.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNT: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    yours(),
    with_counter(CounterKind::PlusOne),
])));

pub static CARD: CardDef = Printed::DaiLiAgents
    .abilities(&[
        when_enters(&sequence(&[
            earthbend(target(), Amount::Fixed(1)),
            earthbend(nth_target(1), Amount::Fixed(1)),
        ]))
        .targeting(&[earthbend_target(), earthbend_target()]),
        whenever_attacks(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: COUNT,
            },
            Effect::GainLife {
                player: you(),
                amount: COUNT,
            },
        ])),
    ])
    .card();
