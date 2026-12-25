// Generated from the card store by `just card header`: notes go below the end marker.
//! Failed Conversion {4}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -4/-4.
//! When enchanted creature dies, surveil 2. (Look at the top two cards of your library, then put
//! any number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread e5d1da081353, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FailedConversion
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-4, -4)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&surveil(you(), 2)),
    ])
    .card();
