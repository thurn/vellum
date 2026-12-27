// Generated from the card store by `just card header`: notes go below the end marker.
//! Knollspine Invocation {1}{R}{R}
//! Enchantment
//!
//! {X}, Discard a card with mana value X: This enchantment deals X damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnollspineInvocation
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}"),
        &[CostPart::discard(mana_value_is_x())],
    ))
    .x_from_cost()
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(vellum_card::SpecIx::new(0)),
        amount: Amount::X,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
