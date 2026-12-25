// Generated from the card store by `just card header`: notes go below the end marker.
//! Troll Negotiations {2}{G}{G}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature you control. Then it fights target creature an
//! opponent controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 7de3ed6cca43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollNegotiations
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
