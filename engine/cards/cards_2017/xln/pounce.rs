// Generated from the card store by `just card header`: notes go below the end marker.
//! Pounce {1}{G}
//! Instant
//!
//! Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
// End of the generated card header.
// Provisional (unread 8c4f7df5e69d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pounce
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
        .effect(&fight(target(), nth_target(1)))])
    .card();
