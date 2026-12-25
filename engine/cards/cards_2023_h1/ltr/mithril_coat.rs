// Generated from the card store by `just card header`: notes go below the end marker.
//! Mithril Coat {3}
//! Legendary Artifact — Equipment
//!
//! Flash
//! Indestructible
//! When Mithril Coat enters, attach it to target legendary creature you control.
//! Equipped creature has indestructible.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 50763d21d306, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MithrilCoat
    .keywords(Keywords::FLASH.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
