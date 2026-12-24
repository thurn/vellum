// Generated from the card store by `just card header`: notes go below the end marker.
//! Fissure {3}{R}{R}
//! Instant
//!
//! Destroy target creature or land. It can't be regenerated.
// End of the generated card header.
// Provisional (unread addeb89c61dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fissure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
