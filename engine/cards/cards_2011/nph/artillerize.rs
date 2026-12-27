// Generated from the card store by `just card header`: notes go below the end marker.
//! Artillerize {3}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Artillerize deals 5 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Artillerize
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(5))])
    .card();
