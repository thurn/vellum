// Generated from the card store by `just card header`: notes go below the end marker.
//! Abduction {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, untap enchanted creature.
//! You control enchanted creature.
//! When enchanted creature dies, return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread 3c27c2995a5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Abduction
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Untap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield(that_card()))),
    ])
    .wordings(&[Wording::of(3).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
