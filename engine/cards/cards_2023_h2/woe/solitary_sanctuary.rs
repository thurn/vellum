// Generated from the card store by `just card header`: notes go below the end marker.
//! Solitary Sanctuary {2}{W}
//! Enchantment
//!
//! When this enchantment enters, tap target creature an opponent controls and put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Whenever you tap an untapped creature an opponent controls, put a +1/+1 counter on target
//! creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "[A] creature an opponent controls."
const THEIR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::SolitarySanctuary
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, THEIR_CREATURE))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::triggered(&const { Trigger::taps(Players::You, Subject::A(THEIR_CREATURE)) })
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
