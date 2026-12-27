// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Rift {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a land.
//! Magma Rift deals 5 damage to target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaRift
    .additional_cost(&[CostPart::sacrifice(land())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
