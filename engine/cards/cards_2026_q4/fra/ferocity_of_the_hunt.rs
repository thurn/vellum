// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocity of the Hunt {1}{B/G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+0 and has deathtouch.
//! When enchanted creature dies, return that card to the battlefield tapped under its owner's
//! control.
// End of the generated card header.
// Provisional (unread 305eb930edfa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::FerocityOfTheHunt
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(that_card())
        })),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
