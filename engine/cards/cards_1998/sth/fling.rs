// Generated from the card store by `just card header`: notes go below the end marker.
//! Fling {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Fling deals damage equal to the sacrificed creature's power to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Fling
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
