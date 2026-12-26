// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Unsealing {3}{R}
//! Enchantment
//!
//! Whenever you cast a creature spell with power 4, 5, or 6, this enchantment deals 4 damage to any
//! target.
//! Whenever you cast a creature spell with power 7 or greater, this enchantment deals 4 damage to
//! each opponent and each creature and planeswalker they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MIDDLING: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[
        Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(4)),
        Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(5)),
        Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(6)),
    ]),
]);

const HUGE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(7)),
]);

pub static CARD: CardDef = Printed::SarkhansUnsealing
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, MIDDLING))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::triggered(&Trigger::casts(Players::You, HUGE)).effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ),
            amount: Amount::Fixed(4),
        }),
    ])
    .card();
