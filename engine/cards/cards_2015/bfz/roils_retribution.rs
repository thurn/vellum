// Generated from the card store by `just card header`: notes go below the end marker.
//! Roil's Retribution {3}{W}{W}
//! Instant
//!
//! Roil's Retribution deals 5 damage divided as you choose among any number of target attacking or
//! blocking creatures.
// End of the generated card header.
// Phase draft 33c4f55d90d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilsRetribution
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            )
            .range(0, 5),
        )
        .effect(&deal_divided(5))])
    .card();
