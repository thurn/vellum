// Generated from the card store by `just card header`: notes go below the end marker.
//! Unhallowed Pact {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, return that card to the battlefield under your control.
// End of the generated card header.
// Provisional (unread 255a1ac610dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnhallowedPact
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
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            that_card(),
            you(),
        ))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
