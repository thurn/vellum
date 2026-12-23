// Generated from the card store by `just card header`: notes go below the end marker.
//! Dying Wail {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, target player discards two cards.
// End of the generated card header.
// Phase draft b60dd82b8ea6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
