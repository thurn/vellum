// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Fight {1}{R/G}
//! Instant
//!
//! Target creature you control fights another target creature. (Each deals damage equal to its
//! power to the other.)
// End of the generated card header.
// Phase draft e0a0aeeb7565: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitFight
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::creature().distinct(),
        ])
        .effect(&fight(target(), nth_target(1)))])
    .card();
