// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Chant {1}{G/W}
//! Instant
//!
//! Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesChant
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
        ))
        .effect(&destroy(target()))])
    .card();
