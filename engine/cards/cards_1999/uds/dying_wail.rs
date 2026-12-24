// Generated from the card store by `just card header`: notes go below the end marker.
//! Dying Wail {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, target player discards two cards.
// End of the generated card header.
// Provisional (unread b60dd82b8ea6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DyingWail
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
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2)),
    ])
    .card();
