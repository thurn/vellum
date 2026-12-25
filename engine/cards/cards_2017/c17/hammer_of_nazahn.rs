// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer of Nazahn {4}
//! Legendary Artifact — Equipment
//!
//! Whenever Hammer of Nazahn or another Equipment you control enters, you may attach that Equipment
//! to target creature you control.
//! Equipped creature gets +2/+0 and has indestructible.
//! Equip {4}
// End of the generated card header.
// Provisional (unread c9a0624217bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HammerOfNazahn
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &attach(that_card(), target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Equipment))])])
    .card();
