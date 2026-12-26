// Generated from the card store by `just card header`: notes go below the end marker.
//! Bequeathal {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, you draw two cards.
// End of the generated card header.
// Provisional (unread e422e85992be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bequeathal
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
        .effect(&draw(you(), 2)),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();
