// Generated from the card store by `just card header`: notes go below the end marker.
//! Daredevil's Billy Club {1}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, it deals 2 damage to any target and 1 damage to you.
//! Equipped creature gets +1/+0 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread aeafd1dc7eba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaredevilsBillyClub
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(2),
                deal_damage_to(you(), 1),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
