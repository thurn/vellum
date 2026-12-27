// Generated from the card store by `just card header`: notes go below the end marker.
//! Mayael's Aria {R}{G}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, put a +1/+1 counter on each creature you control if you control
//! a creature with power 5 or greater. Then you gain 10 life if you control a creature with power
//! 10 or greater. Then you win the game if you control a creature with power 20 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MayaelsAria
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(5),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(10),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 10),
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(20),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &win_game(you()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen, Join::StopThen])])
    .card();
