// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Dynamo {5}{R}{R}
//! Creature — Goblin Mutant, 4/4
//!
//! {T}: This creature deals 1 damage to any target.
//! {X}{R}, {T}, Sacrifice this creature: It deals X damage to any target.
// End of the generated card header.
// Provisional (unread e89ce623ce10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoblinDynamo
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(
            mana("{X}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        }),
    ])
    .card();
