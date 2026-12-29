// Generated from the card store by `just card header`: notes go below the end marker.
//! Stunning Shot {1}{W}
//! Sorcery
//!
//! Put two +1/+1 counters on up to one target creature you control. Tap up to one target creature
//! an opponent controls and put a stun counter on it. (If a permanent with a stun counter would
//! become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StunningShot
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            Effect::Tap(nth_target(1)),
            add_counters(nth_target(1), CounterKind::Stun, 1),
        ]))])
    .card();
