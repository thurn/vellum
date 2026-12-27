// Generated from the card store by `just card header`: notes go below the end marker.
//! Crusher Zendikon {2}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a 4/2 red Beast creature with trample. It's still a land.
//! When enchanted land dies, return that card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::CrusherZendikon
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(land())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(2)),
                Modification::SetColors(Colors::RED),
                Modification::AddSubtype(Subtype::Beast),
                Modification::AddKeywords(Keywords::TRAMPLE),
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
