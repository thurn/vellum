// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharae of Numbing Depths {2}{W}{U}
//! Legendary Creature — Merfolk Wizard, 2/3
//!
//! When Sharae enters, tap target creature an opponent controls and put a stun counter on it. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
//! Whenever you tap one or more untapped creatures your opponents control, draw a card. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "[A] creature an opponent controls."
const THEIR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::SharaeOfNumbingDepths
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, THEIR_CREATURE))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::triggered(
            &const { Trigger::taps(Players::You, Subject::A(THEIR_CREATURE)).batched() },
        )
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
