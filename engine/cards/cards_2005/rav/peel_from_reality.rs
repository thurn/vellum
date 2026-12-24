// Generated from the card store by `just card header`: notes go below the end marker.
//! Peel from Reality {1}{U}
//! Instant
//!
//! Return target creature you control and target creature you don't control to their owners' hands.
// End of the generated card header.
// Provisional (unread 44b99e9eade5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeelFromReality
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
        .effect(&return_to_hand(Objects::And(&target(), &nth_target(1))))])
    .card();
