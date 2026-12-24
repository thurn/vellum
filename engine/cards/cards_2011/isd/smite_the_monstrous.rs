// Generated from the card store by `just card header`: notes go below the end marker.
//! Smite the Monstrous {3}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater.
// End of the generated card header.
// Provisional (unread 95e0bd3f30aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmiteTheMonstrous
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&destroy(target()))])
    .card();
