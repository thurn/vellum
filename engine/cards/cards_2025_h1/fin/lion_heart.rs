// Generated from the card store by `just card header`: notes go below the end marker.
//! Lion Heart {4}
//! Artifact — Equipment
//!
//! When this Equipment enters, it deals 2 damage to any target.
//! Equipped creature gets +2/+1.
//! Equip {2}
// End of the generated card header.
// Provisional (unread bf53738876e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LionHeart
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
