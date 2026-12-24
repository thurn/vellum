// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutant's Prey {G}
//! Instant
//!
//! Target creature you control with a +1/+1 counter on it fights target creature an opponent
//! controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread d35b5469dde9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutantsPrey
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&fight(target(), nth_target(1)))])
    .card();
