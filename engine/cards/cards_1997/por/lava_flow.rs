// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Flow {3}{R}{R}
//! Sorcery
//!
//! Destroy target creature or land.
// End of the generated card header.
// Provisional (unread 4f02f0d7d640, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaFlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
