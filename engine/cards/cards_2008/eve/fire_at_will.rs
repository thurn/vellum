// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire at Will {R/W}{R/W}{R/W}
//! Instant
//!
//! Fire at Will deals 3 damage divided as you choose among one, two, or three target attacking or
//! blocking creatures.
// End of the generated card header.
// Provisional (unread f47852fb5bd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireAtWill
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            )
            .range(1, 3),
        )
        .effect(&deal_divided(3))])
    .card();
