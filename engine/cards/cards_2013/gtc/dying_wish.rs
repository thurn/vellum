// Generated from the card store by `just card header`: notes go below the end marker.
//! Dying Wish {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When enchanted creature dies, target player loses X life and you gain X life, where X is its
//! power.
// End of the generated card header.
// Provisional (unread c7a9e154dc77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DyingWish
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Power(Objects::TriggeredOn),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::TriggeredOn),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
