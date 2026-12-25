// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunt the Weak {3}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. Then that creature fights target creature
//! you don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 4fbf90782a79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntTheWeak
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
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
