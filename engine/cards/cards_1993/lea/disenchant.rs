// Generated from the card store by `just card header`: notes go below the end marker.
//! Disenchant {1}{W}
//! Instant
//!
//! Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disenchant
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT),
        )))
        .effect(&destroy(target()))])
    .card();
