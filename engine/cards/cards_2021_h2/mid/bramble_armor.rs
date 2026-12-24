// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramble Armor {1}{G}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+1.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread bc71e278f106, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrambleArmor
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
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
