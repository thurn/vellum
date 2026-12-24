// Generated from the card store by `just card header`: notes go below the end marker.
//! Most Wanted {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +2/+1.
//! When enchanted creature dies, create two Treasure tokens.
// End of the generated card header.
// Provisional (unread 1dc13a582ca6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MostWanted
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &TREASURE, 2)),
    ])
    .card()
    .creating(&[&TREASURE]);
