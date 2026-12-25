// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Ascendancy {G}{W}{U}
//! Enchantment
//!
//! At the beginning of your end step, put a +1/+1 counter on each creature you control and a
//! loyalty counter on each planeswalker you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokersAscendancy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::Loyalty,
                1,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
