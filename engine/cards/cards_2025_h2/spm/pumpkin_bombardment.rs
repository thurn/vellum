// Generated from the card store by `just card header`: notes go below the end marker.
//! Pumpkin Bombardment {B/R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card or pay {2}.
//! Pumpkin Bombardment deals 3 damage to target creature.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PumpkinBombardment
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::discard(Filter::Any)),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
