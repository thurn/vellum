// Generated from the card store by `just card header`: notes go below the end marker.
//! Shining Armor {1}{W}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target Knight you control.
//! Equipped creature gets +0/+2 and has vigilance.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft ba5fe9bbb36a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiningArmor
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Knight),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
