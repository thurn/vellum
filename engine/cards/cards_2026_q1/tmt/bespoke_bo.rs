// Generated from the card store by `just card header`: notes go below the end marker.
//! Bespoke Bō {2}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, return up to one other target nonland permanent to its owner's hand.
//! Equipped creature gets +2/+1 and has vigilance.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft f1bc5aa0c640: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BespokeBo
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
