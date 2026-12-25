// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Guardian {1}{W}{W}
//! Creature — Human Cleric, 1/4
//!
//! Sacrifice this creature: The next time a source of your choice would deal damage to any target
//! this turn, prevent that damage.
// End of the generated card header.
// Provisional (unread ad3a23a9023c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SanctumGuardian
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&prevent_damage(
            Recipients::target(SpecIx::new(0)),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        ))])
    .card();
