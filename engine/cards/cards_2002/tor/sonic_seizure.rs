// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonic Seizure {R}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card at random.
//! Sonic Seizure deals 3 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SonicSeizure
    .additional_cost(&[CostPart::discard_at_random(1)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
