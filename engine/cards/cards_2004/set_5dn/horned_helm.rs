// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Helm {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has trample.
//! {G}{G}: Attach this Equipment to target creature you control.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ebd8e56b086e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornedHelm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{G}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{1}")),
    ])
    .card();
