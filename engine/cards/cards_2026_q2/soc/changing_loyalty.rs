// Generated from the card store by `just card header`: notes go below the end marker.
//! Changing Loyalty {1}{B}
//! Enchantment — Aura
//!
//! Flash
//! Replicate {2} (When you cast this spell, copy it for each time you paid its replicate cost. You
//! may choose new targets for the copies. Copies become tokens.)
//! Enchant creature
//! When enchanted creature dies, return it to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangingLoyalty
    .keywords(Keywords::FLASH)
    .casting(&[CastingOption::Replicate {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            that_card(),
            you(),
        ))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
