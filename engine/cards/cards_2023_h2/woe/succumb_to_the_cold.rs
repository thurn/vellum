// Generated from the card store by `just card header`: notes go below the end marker.
//! Succumb to the Cold {2}{U}
//! Instant
//!
//! Tap one or two target creatures an opponent controls. Put a stun counter on each of them. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuccumbToTheCold
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            )
            .range(1, 2),
        )
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))])
    .card();
