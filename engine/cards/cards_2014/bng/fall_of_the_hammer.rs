// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the Hammer {1}{R}
//! Instant
//!
//! Target creature you control deals damage equal to its power to another target creature.
// End of the generated card header.
// Provisional (unread 8f98b2b3bfaf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallOfTheHammer
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::creature().distinct(),
        ])
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(nth_target(1)),
            Amount::Power(target()),
        ))])
    .card();
