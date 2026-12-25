// Generated from the card store by `just card header`: notes go below the end marker.
//! Concealed Weapon {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0.
//! Disguise {2}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this Equipment is turned face up, attach it to target creature you control.
//! Equip {1}{R}
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcealedWeapon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{1}{R}")),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{2}{R}")))])
    .card();
