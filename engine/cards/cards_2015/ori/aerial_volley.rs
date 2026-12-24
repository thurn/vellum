// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Volley {G}
//! Instant
//!
//! Aerial Volley deals 3 damage divided as you choose among one, two, or three target creatures
//! with flying.
// End of the generated card header.
// Provisional (unread 27cf1ede6110, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialVolley
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )
            .range(1, 3),
        )
        .effect(&deal_divided(3))])
    .card();
