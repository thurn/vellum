// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractal Mascot {4}{G}{U}
//! Creature — Fractal Elk, 6/6
//!
//! Trample
//! When this creature enters, tap target creature an opponent controls. Put a stun counter on it.
//! (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread ac5facde8e83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FractalMascot
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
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
        ]))])
    .card();
