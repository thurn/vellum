// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Legionnaire {R}{W}
//! Creature — Goblin Soldier, 2/2
//!
//! {R}, Sacrifice this creature: It deals 2 damage to any target.
//! {W}, Sacrifice this creature: Prevent the next 2 damage that would be dealt to any target this
//! turn.
// End of the generated card header.
// Provisional (unread 42f7f447fe4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoblinLegionnaire
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2)),
    ])
    .card();
