// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Flare {2}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature or enchantment.
//! Final Flare deals 5 damage to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalFlare
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::CREATURE.union(Types::ENCHANTMENT),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
