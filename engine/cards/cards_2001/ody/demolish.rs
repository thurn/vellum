// Generated from the card store by `just card header`: notes go below the end marker.
//! Demolish {3}{R}
//! Sorcery
//!
//! Destroy target artifact or land.
// End of the generated card header.
// Provisional (unread 3bfd7d61bb9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Demolish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
