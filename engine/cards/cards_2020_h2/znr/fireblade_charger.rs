// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireblade Charger {R}
//! Creature — Goblin Warrior, 1/1
//!
//! As long as this creature is equipped, it has haste.
//! When this creature dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Phase draft 9912353a5505: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FirebladeCharger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
