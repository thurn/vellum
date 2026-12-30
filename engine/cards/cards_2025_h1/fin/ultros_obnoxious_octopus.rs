// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultros, Obnoxious Octopus {1}{U}
//! Legendary Creature — Octopus, 2/1
//!
//! Whenever you cast a noncreature spell, if at least four mana was spent to cast it, tap target
//! creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter
//! would become untapped, remove one from it instead.)
//! Whenever you cast a noncreature spell, if at least eight mana was spent to cast it, put eight
//! +1/+1 counters on Ultros.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

const EIGHT_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::UltrosObnoxiousOctopus
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&FOUR_MANA)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&EIGHT_MANA)
            .effect(&add_counters(this(), CounterKind::PlusOne, 8)),
    ])
    .card();
