// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Watch {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, its controller loses life equal to its power and you gain life
//! equal to its toughness.
// End of the generated card header.
// Provisional (unread 63bf28a4a4c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathWatch
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            Effect::LoseLife {
                player: controller_of(that_card()),
                amount: Amount::Power(Objects::TriggeredOn),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::TriggeredOn),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
