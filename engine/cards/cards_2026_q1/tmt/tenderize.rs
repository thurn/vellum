// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenderize {1}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (unread f66232490646, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tenderize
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
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(nth_target(1)),
            Amount::Power(target()),
        ))])
    .card();
