// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Grenade {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a Goblin.
//! Goblin Grenade deals 5 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGrenade
    .additional_cost(&[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(5))])
    .card();
