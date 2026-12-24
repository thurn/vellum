// Generated from the card store by `just card header`: notes go below the end marker.
//! Meltstrider's Gear {G}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+1 and has reach.
//! Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 1e680b31b06b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeltstridersGear
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{5}")),
    ])
    .card();
