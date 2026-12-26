// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwindle {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -6/-0.
//! When enchanted creature blocks, destroy it. (The attacking creature remains blocked.)
// End of the generated card header.
// Provisional (unread 9a915054e6ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dwindle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-6, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&destroy(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
