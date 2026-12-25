// Generated from the card store by `just card header`: notes go below the end marker.
//! Fruit of the First Tree {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, you gain X life and draw X cards, where X is its toughness.
// End of the generated card header.
// Provisional (unread 7bdceb123f19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FruitOfTheFirstTree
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
        .where_x()
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::TriggeredOn),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Toughness(Objects::TriggeredOn),
            },
        ])),
    ])
    .card();
