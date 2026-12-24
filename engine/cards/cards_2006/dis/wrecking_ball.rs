// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Ball {2}{B}{R}
//! Instant
//!
//! Destroy target creature or land.
// End of the generated card header.
// Provisional (unread db70e053de0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckingBall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
