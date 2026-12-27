// Generated from the card store by `just card header`: notes go below the end marker.
//! Collateral Damage {R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Collateral Damage deals 3 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollateralDamage
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
