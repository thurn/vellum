// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Abandon {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Reckless Abandon deals 4 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessAbandon
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
