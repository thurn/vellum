// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee's Embrace {R}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! When enchanted creature dies, return that card to its owner's hand.
// End of the generated card header.
// Provisional (unread 8ec0d1253881, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SqueesEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_to_hand(that_card())),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
