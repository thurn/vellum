// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Crush {4}{G}
//! Instant
//!
//! Destroy target artifact or enchantment and up to one other target artifact or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_ENCHANTMENT: Filter = Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT));

pub static CARD: CardDef = Printed::RelicCrush
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(ARTIFACT_OR_ENCHANTMENT),
            TargetSpec::up_to_one(TargetKind::Permanent, ARTIFACT_OR_ENCHANTMENT).distinct(),
        ])
        .effect(&destroy(Objects::And(&nth_target(0), &nth_target(1))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
