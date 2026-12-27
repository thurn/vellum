// Generated from the card store by `just card header`: notes go below the end marker.
//! Favor of the Woods {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature blocks, you gain 3 life.
// End of the generated card header.
// Provisional (unread b7316231cc23, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FavorOfTheWoods
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&gain_life(you(), 3)),
    ])
    .card();
