// Generated from the card store by `just card header`: notes go below the end marker.
//! Roil's Retribution {3}{W}{W}
//! Instant
//!
//! Roil's Retribution deals 5 damage divided as you choose among any number of target attacking or
//! blocking creatures.
// End of the generated card header.
// Provisional (unread 33c4f55d90d1, rulings, ui): `just set debt` says what is left to settle.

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
