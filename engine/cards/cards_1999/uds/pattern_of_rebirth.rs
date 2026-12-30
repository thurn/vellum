// Generated from the card store by `just card header`: notes go below the end marker.
//! Pattern of Rebirth {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, that creature's controller may search their library for a creature
//! card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatternOfRebirth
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
        .effect(&may(
            controller_of(Objects::TriggeredOn),
            &search(
                controller_of(Objects::TriggeredOn),
                creature(),
                Found::OntoBattlefield,
            ),
        )),
    ])
    .card();
