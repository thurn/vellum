// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireblade Charger {R}
//! Creature — Goblin Warrior, 1/1
//!
//! As long as this creature is equipped, it has haste.
//! When this creature dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 9912353a5505, rulings, ui): `just set debt` says what is left to settle.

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
