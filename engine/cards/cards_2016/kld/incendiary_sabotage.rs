// Generated from the card store by `just card header`: notes go below the end marker.
//! Incendiary Sabotage {2}{R}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Incendiary Sabotage deals 3 damage to each creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncendiarySabotage
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(3),
    })])
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .card();
