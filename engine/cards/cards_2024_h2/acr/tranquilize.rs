// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquilize {1}{U}
//! Sorcery
//!
//! Tap target creature an opponent controls and put three stun counters on it. (If a permanent with
//! a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (unread f841d5f0a149, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tranquilize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
