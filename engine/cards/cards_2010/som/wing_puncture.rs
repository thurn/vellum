// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Puncture {G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature with flying.
// End of the generated card header.
// Provisional (unread b17e914bf99a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingPuncture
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
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ),
        ])
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(nth_target(1)),
            Amount::Power(target()),
        ))])
    .card();
