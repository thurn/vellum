// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunder from Within {2}{R}{R}
//! Sorcery — Arcane
//!
//! Destroy target artifact or land.
// End of the generated card header.
// Provisional (unread 26ef0124ea2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderFromWithin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&destroy(target()))])
    .card();
