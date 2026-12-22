// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Vengeance {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or enchantment.
//! Exile target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalVengeance
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::CREATURE.union(Types::ENCHANTMENT),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
