// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Zendikon {1}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a 3/3 black Ooze creature. It's still a land.
//! When enchanted land dies, return that card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::CorruptedZendikon
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(land())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::BLACK),
                Modification::AddSubtype(Subtype::Ooze),
            ],
        }),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) })
            .effect(&return_to_hand(that_card())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[
            (1, Reference::That(ReferenceNoun::Card)),
            (2, Reference::It),
        ]),
    ])
    .card();
